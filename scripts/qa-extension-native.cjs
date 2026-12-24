#!/usr/bin/env node
'use strict';
// End-to-end contract test. The extension runs in Node, with disposable local
// storage and no browser API permissions. Rust opens real OS pipes to --peer.
const assert = require('node:assert/strict');
const {execFile, execFileSync} = require('node:child_process');
const {createHash, randomUUID} = require('node:crypto');
const fs = require('node:fs');
const http = require('node:http');
const os = require('node:os');
const path = require('node:path');
const {setTimeout: wait} = require('node:timers/promises');
const {promisify} = require('node:util');
const request = promisify(execFile);
const data = Buffer.from('Liquid / verificación · 東京\n'.repeat(2048));
const sha256 = createHash('sha256').update(data).digest('hex');
const options = {windowsHide:true, timeout:20000, maxBuffer:1024*1024, encoding:'utf8'};
const versionKey = os.endianness() === 'LE' ? 'UInt32LE' : 'UInt32BE';

// Each client request has a single reply. The host also enforces independent
// 64 KiB bounds and absolute I/O deadlines. Never echo a native payload.
function readExactly(size) {
  const bytes = Buffer.alloc(size);
  for (let offset=0; offset<size;) {
    const n = fs.readSync(0, bytes, offset, size-offset);
    assert.ok(n > 0, 'unexpected end of native pipe');
    offset += n;
  }
  return bytes;
}
function rpc(message) {
  const json = Buffer.from(JSON.stringify(message));
  assert.ok(json.length && json.length <= 65536);
  const frame = Buffer.alloc(4+json.length);
  frame['write'+versionKey](json.length);
  json.copy(frame,4);
  for (let offset=0; offset<frame.length;) {
    const n = fs.writeSync(1, frame, offset, frame.length-offset);
    assert.ok(n > 0);
    offset += n;
  }
  const size = readExactly(4)['read'+versionKey]();
  assert.ok(size > 0 && size <= 65536);
  const response = readExactly(size).toString();
  assert.ok(!response.includes('canary') && !response.includes('127.0.0.1'));
  return JSON.parse(response);
}

async function peer(expectedBinding) {
  const {LIQUID_DATA_DIR:home, LIQUID_EXTENSION_QA_TARGET:target,
    LIQUID_EXTENSION_QA_URL:url, LIQUID_EXTENSION_QA_IPC:ipc} = process.env;
  assert.ok(['chromium','firefox'].includes(target));
  assert.match(url, /^http:\/\/127\.0\.0\.1:\d+\/test\.bin$/);
  for (const file of ['core.js','transport.js','auto-policy.js','auto-capture.js']) {
    require(path.join(home,target,file));
  }
  const capture = LiquidCapture;
  const store = {};
  const storage = {
    async get(key) { return key in store ? {[key]:structuredClone(store[key])} : {}; },
    async set(value) { Object.assign(store,structuredClone(value)); }
  };
  let firstReceipt;
  const connect = () => openLiquidPort({
    connectNative(name) {
      assert.equal(name,'liquid.native_host');
      let receive;
      return {
        onMessage:{addListener(handler){ receive=handler; }},
        onDisconnect:{addListener(){}}, disconnect(){},
        postMessage(message) {
          const reply = rpc(message);
          if (message.op==='hello' && reply.result==='hello') {
            assert.equal(reply.binding_id,expectedBinding);
            if (message.v===1) assert.equal(reply.ipc_version,Number(ipc));
          }
          // Drop one actual ACK after dispatch. The new controller must use
          // the saved binding and capture ID, and recover the same batch.
          if (message.op==='prepare_links' && !firstReceipt) {
            firstReceipt = reply;
            throw new Error('test lost ACK');
          }
          receive(reply);
        }
      };
    }
  });
  const controller = () => new capture.Controller({uuid:randomUUID,connect,storage});
  assert.deepEqual(await controller().act({op:'check'}), {ok:true,ready:true});
  const text = url+'?canary=1\r\n'+url+'?name=試験';
  const pending = await controller().act({op:'prepare', text});
  assert.equal(pending.code, 'outcome_unknown');
  assert.equal(pending.pending_id, firstReceipt.capture_id);
  const retried = await controller().act({op:'retry',capture_id:pending.pending_id});
  assert.equal(retried.ok,true);
  assert.equal(retried.receipt.batch_id,firstReceipt.batch_id);
  assert.equal(retried.receipt.entries,2);
  assert.equal(retried.receipt.accepted_entries,0);
  assert.equal(retried.receipt.invalid_entries,0);
  assert.ok(!JSON.stringify(store).includes('canary'));
  const wrong = {op:'prepare_links',v:1,request_id:randomUUID(),capture_id:pending.pending_id,
    binding_id:randomUUID(),text};
  assert.equal(capture.checkReply(rpc(wrong),wrong).code,'binding_mismatch');

  const automatic = new LiquidAutoCapture.Native(connect,randomUUID);
  const hello = await automatic.send('hello');
  assert.equal(hello.binding_id,expectedBinding);
  const ticket = {binding_id:hello.binding_id,browser_instance:randomUUID(),download_id:1,
    capture_id:randomUUID(),url,filename:'test.bin',size:data.length,sha256};
  assert.equal((await automatic.send('offer', ticket)).phase,'prepared');
  assert.equal((await automatic.send('status', ticket)).job,null);
  assert.ok(['released','absent'].includes((await automatic.send('release', ticket)).phase));
  const second = {...ticket,capture_id:randomUUID(),download_id:2};
  assert.equal((await automatic.send('offer', second)).phase,'prepared');
  assert.equal(await LiquidAutoPolicy.canReproduce({...second,etag:'"qa-v1"'}),true);
  // No browser is involved. The pause acknowledgement here is test input.
  const accepted = await automatic.send('start', second);
  assert.ok(accepted.job && accepted.phase==='active');
  for (let i=0; i<80; ++i) {
    const {job} = await automatic.send('status', second);
    assert.equal(job.id,accepted.job.id);
    assert.ok(!['failed','cancelled'].includes(job.state));
    if (LiquidAutoCapture.confirmed(second,job)) {
      assert.ok(['released','absent'].includes((await automatic.send('finish',second)).phase));
      automatic.close();
      return;
    }
    await wait(100);
  }
  throw new Error('no verified native takeover');
}

function extensionId(target,folder) {
  const manifest = JSON.parse(fs.readFileSync(path.join(folder,'manifest.json')));
  if (target==='firefox') return manifest.browser_specific_settings.gecko.id;
  const hash = createHash('sha256').update(Buffer.from(manifest.key,'base64')).digest('hex');
  return 'chrome-extension://'+hash.slice(0,32).replace(/./g,d=>String.fromCharCode(97+parseInt(d,16)))+'/';
}

async function exercise(bins,runner,target) {
  const base = fs.realpathSync(os.tmpdir());
  const home = fs.mkdtempSync(path.join(base,'liquid-extension-qa-'));
  const intake = path.join(home,target+'-downloads');
  const folder = path.join(home,target);
  const cli = path.join(bins,process.platform==='win32'?'liquid.exe':'liquid');
  const env = {...process.env,LIQUID_DATA_DIR:home,LOCALAPPDATA:home,
    LIQUID_EXTENSION_QA_NODE:process.execPath,LIQUID_EXTENSION_QA_BIN:bins,LIQUID_EXTENSION_QA_TARGET:target,
    NO_PROXY:'127.0.0.1',no_proxy:'127.0.0.1'};
  const call = (...args) => JSON.parse(execFileSync(cli,['--profile','extension-qa-'+target,'--json',...args],{...options,env}));
  let unexpected=0, hits=0, probes=0, started=false;
  const server = http.createServer((req,res)=>{
    if (req.url!=='/test.bin' || req.headers.cookie || req.headers.authorization || ++hits>12) {
      ++unexpected; res.writeHead(404).end(); return;
    }
    if (req.headers.range==='bytes=0-0' && req.headers['if-range']==='"qa-v1"') ++probes;
    const match = /^bytes=(\d+)-(\d*)$/.exec(req.headers.range || '');
    const start = match ? Number(match[1]) : 0;
    const end = match?.[2] ? Number(match[2]) : data.length-1;
    if (start>end || end>=data.length) { ++unexpected; res.writeHead(416).end(); return; }
    if (match) res.setHeader('Content-Range','bytes '+start+'-'+end+'/'+data.length);
    res.writeHead(match ? 206 : 200,{'Content-Length':end-start+1,'Accept-Ranges':'bytes',ETag:'"qa-v1"'});
    res.end(data.subarray(start,end+1));
  });
  server.maxConnections=4;
  server.requestTimeout=10000;
  try {
    fs.mkdirSync(intake,{mode:0o700});
    execFileSync(process.execPath,[path.resolve(__dirname,'../apps/browser-extension/build.cjs'),target,folder],
      {...options,env});
    env.LIQUID_EXTENSION_QA_ID = extensionId(target,folder);
    await new Promise((resolve,reject)=>server.once('error',reject).listen(0,'127.0.0.1',resolve));
    env.LIQUID_EXTENSION_QA_URL='http://127.0.0.1:'+server.address().port+'/test.bin';
    started=true;
    const initial = call('jobs','list');
    assert.equal(initial.reply.data.total,0);
    env.LIQUID_EXTENSION_QA_IPC = String(initial.schema_version);
    const args = ['--exact','tests::packaged_extension_over_native_pipes','--ignored','--nocapture'];
    const result = await request(runner,args,{...options,env,timeout:60000});
    assert.match(result.stdout,/1 passed; 0 failed/);
    const list = call('links','list').reply.data;
    assert.equal(list.batches.length,1);
    assert.equal(call('jobs','list').reply.data.total,1);
    assert.ok(probes>0 && hits>probes && unexpected===0);
    assert.deepEqual(fs.readFileSync(path.join(intake,'test.bin')),data);
    console.log(JSON.stringify({target,ipc:initial.schema_version,batches:1,jobs:1,
      manualReplay:true,wrongBindingRejected:true,releasedOffer:true,anonymousRange:true,verifiedBytes:data.length,sha256}));
  } finally {
    server.close();
    server.closeAllConnections();
    if (started) call('daemon-stop');
    const resolved = fs.realpathSync(home);
    assert.equal(resolved,home);
    assert.equal(path.dirname(resolved),base);
    assert.match(path.basename(resolved),/^liquid-extension-qa-[\w-]+$/);
    fs.rmSync(resolved,{recursive:true,maxRetries:12,retryDelay:100});
  }
}

async function main() {
  assert.equal(process.argv.length,4,'Usage: node scripts/qa-extension-native.cjs BIN_DIR HOST_TEST_EXECUTABLE');
  if (process.argv[2]==='--peer') return peer(process.argv[3]);
  const bins = fs.realpathSync(process.argv[2]), runner = fs.realpathSync(process.argv[3]);
  for (const target of ['chromium','firefox']) await exercise(bins,runner,target);
}
main().catch(e => {
  console.error(e.stderr || e.message);
  process.exitCode=1;
});
