'use strict';
const test = require('node:test'), assert = require('node:assert/strict');
const {randomUUID} = require('node:crypto');
const {readFileSync} = require('node:fs');
const {resolve} = require('node:path');
require('../src/core.js');
require('../src/transport.js');
const {Controller,limits,capabilities,storageKey,validateText,validateState} = LiquidCapture;
const text = ' https://example.test/%2F?q=%20&token=test \r\nhttps://example.test/日本語';
function lab() {
  const lab = {binding: randomUUID(), sent:[], batches:new Map(), saves:0, nextError:undefined};
  lab.storage = {
    async get(){ return structuredClone(lab.stored ?? {}); },
    async set(value){
      if (++lab.saves === lab.failSave) throw Error('test storage failure');
      lab.stored=structuredClone(value);
    }
  };
  lab.controller = () => new Controller({uuid:randomUUID,storage:lab.storage,connect:() => ({
    close(){}, async exchange(sent) {
      lab.sent.push(sent);
      const base={v:1,request_id:sent.request_id};
      if (sent.op === 'hello') return {...base,result:'hello',binding_id:lab.binding,daemon:'ready',ipc_version:24,
        limits,capabilities,...lab.helloOverride};
      assert.equal(lab.stored[storageKey].pending.find(c=>c.capture_id===sent.capture_id).text,sent.text);
      if (lab.delay) await lab.delay;
      if (lab.error) return {...base,result:'error',code:lab.error,outcome:'rejected',action:'review_in_liquid'};
      const batch = lab.batches.get(sent.capture_id) ?? randomUUID();
      lab.batches.set(sent.capture_id,batch);
      if (lab.drop) throw Error('test reply dropped');
      return {...base,result:'review_record',capture_id:sent.capture_id,batch_id:batch,revision:1,
        entries:2,accepted_entries:0,invalid_entries:0,durable:true,next_action:'review_in_liquid',...lab.override};
    }
  })});
  lab.prepare = () => lab.controller().act({op:'prepare',text});
  lab.retry = capture_id => lab.controller().act({op:'retry',capture_id});
  return lab;
}
test('durable ACK removes URLs and returns stable batch ID',async()=>{
  const l=lab(),r=await l.prepare();
  assert.equal(r.ok,true);assert.ok(l.batches.has(r.receipt.capture_id));assert.equal(l.sent[1].text,text);
  assert.deepEqual(l.stored[storageKey].pending,[]);
  assert.equal(JSON.stringify(await l.controller().overview()).includes('token='),false);
});
for (const fault of ['lost_reply','ack_storage','invalid_reply','terminal_storage']) {
  test('restart/reconcile exact ID, binding and literal after '+fault,async()=>{
    const l=lab();
    if (fault==='lost_reply') l.drop=true;
    if (fault==='invalid_reply') l.override={durable:false};
    if (fault==='ack_storage' || fault==='terminal_storage') l.failSave=2;
    if (fault==='terminal_storage') l.error='batch_removed';
    const uncertain=await l.prepare();
    assert.equal(uncertain.code,'outcome_unknown');assert.equal(uncertain.pending_id,l.sent[1].capture_id);
    const duplicate=await l.prepare();assert.equal(duplicate.pending_id,uncertain.pending_id);assert.equal(l.sent.length,2);
    delete l.override;delete l.drop;delete l.error;
    const recovered=await l.retry(uncertain.pending_id);assert.equal(recovered.ok,true);
    assert.deepEqual(l.sent[3],{...l.sent[1],request_id:l.sent[3].request_id});
    assert.equal(l.batches.size,1);
  });
}
test('first save failure prevents native dispatch',async()=>{
  const l=lab();l.failSave=1;
  assert.equal((await l.prepare()).code,'storage_failed');assert.deepEqual(l.sent.map(x=>x.op),['hello']);assert.equal(l.stored,undefined);
});
test('changed binding refuses exact replay without dispatch',async()=>{
  const l=lab();l.drop=true;const uncertain=await l.prepare();l.binding=randomUUID();
  assert.equal((await l.retry(uncertain.pending_id)).code,'binding_mismatch');
  assert.equal(l.sent.filter(x=>x.op==='prepare_links').length,1);
});
for (const code of ['batch_removed','idempotency_conflict']) test('explicit local closure for '+code,async()=>{
  const l=lab();l.error=code;const {pending_id}=await l.prepare();
  assert.equal((await l.retry(pending_id)).code,'reconcile_required');
  const close={op:'close',capture_id:pending_id};
  assert.equal((await l.controller().act(close)).code,'reconcile_required');
  assert.equal((await l.controller().act({...close,confirmed:true})).closed,true);
  assert.equal(JSON.stringify(l.stored).includes('token='),false);assert.equal(l.sent.length,2);
  assert.deepEqual((await l.controller().overview()).closed,[{capture_id:pending_id,binding_id:l.binding,code}]);
});
test('uncertain intent cannot be discarded, legacy migration preserves it',async()=>{
  const l=lab();l.drop=true;const {pending_id}=await l.prepare();const state=l.stored[storageKey];
  delete state.closed;state.v=1;
  assert.equal((await l.controller().overview()).pending[0].capture_id,pending_id);assert.equal(state.v,1);
  assert.equal((await l.controller().act({op:'close',confirmed:true,capture_id:pending_id})).code,'reconcile_required');
  l.drop=false;assert.equal((await l.retry(pending_id)).receipt.capture_id,pending_id);
  assert.equal(l.stored[storageKey].v,2);
});
for (const value of [null,{v:3,pending:[]},{v:2,pending:[],receipts:[],closed:[],extra:true}]) test('invalid storage preserved '+JSON.stringify(value),async()=>{
  const l=lab();l.stored={[storageKey]:value};const before=structuredClone(l.stored);
  assert.equal((await l.prepare()).code,'storage_invalid');assert.deepEqual(l.stored,before);assert.equal(l.sent.length,0);
});
test('concurrent mutation rejected immediately without native session',async()=>{
  const l=lab(),c=l.controller();let done;l.delay=new Promise(r=>{done=r;});
  const first=c.act({op:'prepare',text});assert.equal((await c.act({op:'prepare',text})).code,'busy');
  done();assert.equal((await first).ok,true);assert.equal(l.batches.size,1);
});
test('wrong capabilities rejected before intent save',async()=>{
  const l=lab();l.helloOverride={capabilities:{...capabilities,transfer_start:true}};
  assert.equal((await l.prepare()).code,'invalid_response');assert.equal(l.stored,undefined);
});
test('manual capture accepts the current host and reviewed v1 peers', async () => {
  const source = readFileSync(resolve(__dirname,'../../../crates/liquid-protocol/src/lib.rs'),'utf8');
  const current = source.match(/pub const PROTOCOL_VERSION:\s*u32\s*=\s*(\d+);/);
  assert.ok(current, 'find the IPC version actually sent by the native host');
  for (const ipc_version of new Set([Number(current[1]),24,25,28,29,30])) {
    const l = lab();
    l.helloOverride = {ipc_version};
    assert.deepEqual(await l.controller().act({op:'check'}), {ok:true,ready:true}, 'IPC '+ipc_version);
    assert.equal((await l.prepare()).receipt.entries, 2);
    assert.deepEqual(l.sent.map(r=>r.op), ['hello','hello','prepare_links']);
  }
});
test('manual capture refuses unreviewed versions, widened limits or extra fields before saving', async () => {
  for (const fields of [
    ...[23,26,27,31,29.5,'30',null].map(ipc_version=>({ipc_version})),
    {ipc_version:30,limits:{...limits,entries:129}},
    {ipc_version:30,capabilities:{...capabilities,session_transfer:true}},
    {ipc_version:30,extra:true}
  ]) {
    const l = lab();
    l.helloOverride = fields;
    assert.equal((await l.prepare()).code,'invalid_response');
    assert.deepEqual(l.sent.map(r=>r.op), ['hello']);
    assert.equal(l.stored,undefined);
  }
});
for (const invalid of ['','\t','https://user:x@a/','file:///etc/passwd','https://a/\0','https://a/\u0085','https://a/\ud800','https:\\\\a',
  'http://x/\rhttp://y/','http://x/\n'.repeat(129),' '+ 'http://x/'+'a'.repeat(8183)]) test('invalid/over-limit input '+invalid.length+' '+JSON.stringify(invalid.slice(0,12)),()=>{
    assert.throws(()=>validateText(invalid));
  });
test('UTF-8 byte budget and line boundary',()=>{
  assert.equal(validateText('http://a/'+'a'.repeat(8183)),1);assert.throws(()=>validateText('http://a/'+'é'.repeat(4092)));
  assert.equal(validateText(Array(128).fill('http://a/').join('\n')),128);
});
test('tampered receipt cannot be persisted',()=>{
  assert.throws(()=>validateState({v:2,pending:[],closed:[],receipts:[{capture_id:randomUUID(),token:'secret'}]}));
});
test('native port disconnect, timeout and stale unsolicited reply stop the session',async()=>{
  function pair(){
    const events=()=>({addListener(f){this.emit=f}});
    const port={onDisconnect:events(),onMessage:events(),postMessage(){},disconnect(){this.closed=true;}};
    return {port,s:openLiquidPort({connectNative:()=>port},10)};
  }
  let {port,s}=pair();const p=s.exchange({});await assert.rejects(s.exchange({}));port.onDisconnect.emit();await assert.rejects(p);
  ({port,s}=pair());await assert.rejects(s.exchange({}));assert.equal(port.closed,true);
  ({port,s}=pair());port.onMessage.emit({});await assert.rejects(s.exchange({}));assert.equal(port.closed,true);
});
