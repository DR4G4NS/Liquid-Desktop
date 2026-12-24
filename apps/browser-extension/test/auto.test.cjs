'use strict';
const test=require('node:test'), assert=require('node:assert/strict'), {randomUUID,createHash}=require('node:crypto');
require('../src/core.js');require('../src/auto-policy.js');require('../src/auto-capture.js');
const P=LiquidAutoPolicy, T=LiquidAutoCapture, origin='https://public.test:8443',
  url=origin+'/actual.bin', stamp='2026-11-30T10:00:00.000Z', hash=createHash('sha256').update('example').digest();
const rule=P.rule(origin,['/excluded']), startTime=Date.parse(stamp), iid=randomUUID(), binding=randomUUID();
const item={id:11,incognito:false,url,referrer:origin+'/',startTime:stamp,state:'in_progress',paused:false,canResume:false,bytesReceived:2,totalBytes:7,danger:'safe'};
const details={url,type:'main_frame',originUrl:origin+'/',method:'GET',requestId:'abc',tabId:2,incognito:false,statusCode:200,fromCache:false,responseHeaders:Object.entries(
  {'content-disposition':'attachment','content-length':'7','content-digest':'sha-256=:'+hash.toString('base64')+':','etag':'"v1"'}).map(([name,value])=>({name,value}))};
const proof={...P.evidence(details),filename:'actual.bin',download_id:11,startTime:stamp};
test('only one exact origin and user exclusions, without sign-in paths or URL credentials',()=>{
  assert.equal(P.permission(rule).origins[0],'https://public.test/*');
  for(const other of ['https://user@public.test:8443/file.bin',origin+'/login/file',origin+'/a/%70rivate/f',origin+'/excluded/a',
    origin+'/x?auth=abc','https://public.test/x','https://other.test:8443/f','blob:'+url])assert.equal(P.eligibleUrl(other,rule),false,other);
  assert.equal(P.eligibleUrl(url,rule),true);assert.throws(()=>P.rule(origin+'/path'));
});
test('digest, kind, privacy, encoding and method attest the original attachment',()=>{
  assert.equal(proof.sha256,hash.toString('hex'));
  for(const field of [{incognito:true},{method:'POST'},{fromCache:true},{tabId:-1},{statusCode:206}])assert.equal(P.evidence({...details,...field}),null);
  for(const extra of [['content-digest','duplicate'],['vary','Authorization'],['cache-control','private'],['content-encoding','gzip']])
    assert.equal(P.evidence({...details,responseHeaders:[...details.responseHeaders,{name:extra[0],value:extra[1]}]}),null);
  assert.equal(P.digest('sha-256=:not-a-digest:'),null);
});
test('download match rejects redirect, ambiguity, expired or repeated events and private contexts',()=>{
  let clock=startTime;
  function observer(){const o=new P.Observations(()=>clock);o.before(details,rule);o.response(details);return o;}
  const one=observer();assert.deepEqual(one.match(item,rule),proof);assert.equal(one.match(item,rule),null);
  const two=observer();two.before({...details,method:'POST',requestId:'two'},rule);assert.equal(two.match(item,rule),null);
  const redir=observer();redir.redirect(details);assert.equal(redir.match(item,rule),null);
  const late=observer();clock+=12000;assert.equal(late.match(item,rule),null);clock=startTime;
  for(const override of [{incognito:true},{byExtensionId:'test'},{finalUrl:origin+'/another-file'},{totalBytes:8},{paused:true}])
    assert.equal(observer().match({...item,...override},rule),null);
});
test('Firefox can emit onCreated before headers; both event orders need matching GET and origin',()=>{
  for(const first of ['download','headers']) {
    const o=new P.Observations(()=>startTime), deliveries=[], p=new P.PendingDownloads(o,v=>deliveries.push(v),()=>startTime);
    o.before(details,rule);
    if(first==='download') {p.created(item,rule);p.headers(details,rule);} else {p.headers(details,rule);p.created(item,rule);}
    assert.equal(deliveries.length,1);
  }
  for(const odd of [{tabId:-1},{type:'xmlhttprequest'},{originUrl:'https://another.test/'}]) {
    const o=new P.Observations(()=>startTime);o.before({...details,...odd},rule);o.response(details);assert.equal(o.match(item,rule),null);
  }
  const o=new P.Observations(()=>startTime),result=[],p=new P.PendingDownloads(o,v=>result.push(v),()=>startTime);
  o.before(details,rule);p.created(item,rule);p.created({...item,id:12},rule);p.headers(details,rule);assert.equal(result.length,0);
});
test('filename accepts Unicode data and excludes paths and reserved device names',()=>{
  assert.equal(P.filenameOf(origin+'/caf%C3%A9.bin'),'café.bin');
  for(const file of ['%2e%2e%2fescape','CON.txt','conin$.data','CONOUT$','LPT0','COM%C2%B9.txt','lpt%C2%B3.pdf','a%3ab','file%00.bin'])assert.equal(P.filenameOf(origin+'/'+file),null,file);
});
test('anonymous preflight requires exact one-byte conditional range and identical strong validator',async()=>{
  const reply={status:206,url,headers:new Headers({'Content-Range':'bytes 0-0/7','ETag':'"v1"','Content-Length':'1'}),
    body:new Response('x').body};
  assert.equal(await P.canReproduce(proof,async(src,opts)=>{assert.equal(src,url);assert.equal(opts.credentials,'omit');
    assert.equal(opts.referrerPolicy,'no-referrer');assert.equal(opts.redirect,'error');assert.deepEqual(opts.headers,{Range:'bytes=0-0','If-Range':'"v1"'});return reply;}),true);
  for(const override of [{status:200},{url:origin+'/new'}, {body:new Response('xx').body},{headers:new Headers({'content-range':'bytes 0-0/7','etag':'W/"v1"','content-length':'1'})}])
    assert.equal(await P.canReproduce(proof,async()=>({...reply,...override})),false);
});
function harness(){
  const data={},calls=[],download={...item}, jobId=randomUUID(),opts={allowed:true,probe:true,phase:'prepared',job:null};
  const storage={async get(k){return structuredClone(Object.hasOwn(data,k)?{[k]:data[k]}:{});},async set(v){Object.assign(data,structuredClone(v));},async remove(k){delete data[k];}};
  const downloads={async search(){return [structuredClone(download)];},async pause(){calls.push('pause');Object.assign(download,{paused:true,canResume:true,state:'interrupted',error:'USER_CANCELED'});},
    async resume(){calls.push('resume');Object.assign(download,{paused:false,canResume:false,state:'in_progress'});},
    async cancel(){calls.push('cancel');if(!opts.deferCancel)Object.assign(download,{paused:!!opts.stickyPause,canResume:false,state:'interrupted',error:'USER_CANCELED'});}};
  const native={async send(op){calls.push(op);if(opts.fail===op)throw new Error('offline');
    if(op==='hello')return {binding_id:binding};
    if(op==='start'){assert.equal(data[T.key].step,'starting');assert.ok(download.paused);opts.phase='active';opts.job={id:jobId,state:'transferring'};}
    if(op==='release'||op==='finish'){opts.phase='released';opts.job=null;}
    return {phase:opts.phase,job:opts.job};
  }};
  const transfers=()=>new T.Transfers({storage,downloads:()=>downloads,native,proof:async()=>opts.probe,uuid:randomUUID,allowed:async()=>opts.allowed,wait:async()=>{}});
  const matched=()=>{opts.job={id:jobId,state:'completed',verification:'matched',expected_sha256:proof.sha256,local_sha256:proof.sha256,received:7,total:7};};
  return {data,calls,opts,download,transfers,matched};
}
test('prepare and independently prove GET before pausing, start once and cancel only on confirmed SHA/size',async()=>{
  const h=harness();await h.transfers().take(proof,iid);assert.deepEqual(h.calls,['hello','offer','pause','start']);assert.ok(!Object.hasOwn(h.data[T.key],'etag'));
  await h.transfers().recover();assert.ok(!h.calls.includes('cancel'));h.matched();
  await h.transfers().recover();assert.deepEqual(h.calls.slice(-3),['status','cancel','finish']);
  assert.equal(h.data[T.key],undefined);assert.equal(h.data[T.historyKey][0].result,'liquid');
  assert.ok(!JSON.stringify(h.data).includes(origin));
});
test('offer loss, failed probe and browser completion before pause preserve original without issuing start',async()=>{
  for(const variant of ['hello','offer','probe','completed']){
    const h=harness();
    if(variant==='probe')h.opts.probe=false;else if(variant==='completed')h.download.state='complete';else h.opts.fail=variant;
    await h.transfers().take(proof,iid);assert.ok(!h.calls.includes('pause'));assert.ok(!h.calls.includes('start'));assert.ok(!h.calls.includes('cancel'));
  }
});
test('uncertain start survives worker restart and browser resumes only after confirmed release',async()=>{
  const h=harness();h.opts.fail='start';await h.transfers().take(proof,iid);assert.equal(h.data[T.key].step,'uncertain');
  h.opts.fail='release';await assert.rejects(h.transfers().recover(true));assert.ok(!h.calls.includes('resume'));assert.equal(h.data[T.key].step,'releasing');
  h.opts.fail=null;await h.transfers().recover();assert.equal(h.data[T.key],undefined);assert.ok(h.calls.includes('resume'));assert.ok(!h.calls.includes('cancel'));
});
test('hash mismatch, wrong size, revoked permission, user-resumed download and changed identity never cancel original',async()=>{
  for(const variant of ['hash','size','revoked','resumed','reused']){
    const h=harness();await h.transfers().take(proof,iid);h.matched();
    if(variant==='hash')h.opts.job.local_sha256='0'.repeat(64);
    if(variant==='size')h.opts.job.received=8;
    if(variant==='revoked')h.opts.allowed=false;
    if(variant==='resumed')Object.assign(h.download,{state:'in_progress',paused:false});
    if(variant==='reused')h.download.startTime='2027-01-01T00:00:00Z';
    await h.transfers().recover();assert.ok(!h.calls.includes('cancel'),variant);
    if(variant==='reused')assert.ok(!h.calls.includes('resume'));
  }
});
test('loss of finish response preserves verified disposition, retries without a second cancellation',async()=>{
  const h=harness();await h.transfers().take(proof,iid);h.matched();h.opts.fail='finish';
  await assert.rejects(h.transfers().recover());assert.equal(h.data[T.key].step,'finishing');
  h.opts.fail=null;await h.transfers().recover();assert.equal(h.calls.filter(op=>op==='cancel').length,1);assert.equal(h.data[T.key],undefined);
});

test('Chromium cancellation may retain paused or deliver the terminal change after the API promise',async()=>{
  for (const delayed of [false,true]) {
    const h=harness();h.opts.stickyPause=true;h.opts.deferCancel=delayed;
    await h.transfers().take(proof,iid);h.matched();await h.transfers().recover();
    if (delayed) {
      assert.equal(h.data[T.key].step,'verified');assert.ok(!h.calls.includes('release'));
      Object.assign(h.download,{state:'interrupted',paused:true,canResume:false,error:'USER_CANCELED'});
      await h.transfers().recover();
    }
    assert.equal(h.data[T.key],undefined);assert.equal(h.data[T.historyKey][0].result,'liquid');
    assert.equal(h.calls.filter(op=>op==='cancel').length,1);
    assert.ok(!h.calls.includes('resume'));
  }
});

test('Firefox resumable paused interruptions must restore the original after failed integrity',async()=>{
  const h=harness();await h.transfers().take(proof,iid);
  assert.deepEqual([h.download.state,h.download.paused,h.download.canResume,h.download.error],['interrupted',true,true,'USER_CANCELED']);
  h.opts.job.state='failed';await h.transfers().recover();
  assert.ok(h.calls.includes('resume'));assert.equal(h.download.state,'in_progress');
  assert.equal(h.data[T.historyKey][0].result,'browser');
});

test('a sleeping worker buffers only bounded public correlation evidence before reading its authorized origin',()=>{
  let clock=startTime;
  const queue=new P.StartupEvents(()=>clock);
  const secret='sensitive-session-marker';
  queue.push('before',{...details,originUrl:origin+'/ref?token='+secret});
  queue.push('headers',{...details,responseHeaders:[...details.responseHeaders,{name:'x-token',value:secret}]});
  queue.push('created',{...item,referrer:origin+'/source?session='+secret,filename:'/home/'+secret});
  queue.push('created',{...item,url:origin+'/private/'+secret});
  queue.push('before',{...details,url:url+'?key='+secret});
  queue.push('headers',{...details,incognito:true});
  assert.equal(queue.items.length,3);assert.ok(!JSON.stringify(queue.items).includes(secret));
  const obs=new P.Observations(()=>clock), seen=[],pending=new P.PendingDownloads(obs,m=>seen.push(m),()=>clock);
  assert.ok(queue.replay((kind,d)=>{
    if(kind==='before') obs.before(d,rule);
    if(kind==='headers') pending.proven(d,d.proof,rule);
    if(kind==='created') pending.created(d,rule);
  }));
  assert.deepEqual(seen,[proof]);
  const full=new P.StartupEvents(()=>clock);
  for(let i=0;i<33;i++)full.push('before',{...details,requestId:String(i)});
  assert.equal(full.items.length,0);assert.equal(full.replay(()=>assert.fail()),false);
  clock+=3001;
  assert.equal(queue.replay(()=>assert.fail()),false);
});
