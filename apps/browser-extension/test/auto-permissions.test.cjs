'use strict';
const {test} = require('node:test');
const assert = require('node:assert/strict');
const vm = require('node:vm');
const fs = require('node:fs');
const path = require('node:path');
const {randomUUID} = require('node:crypto');

const site = 'https://one.test', other = 'https://two.test';
const ruleKey = 'liquidAutomaticRule', ticketKey = 'liquidAutomaticTicket';
const event = () => {
  const listeners = new Set();
  return {addListener:f=>listeners.add(f), removeListener:f=>listeners.delete(f),
    emit(...args){ for (const f of listeners) f(...args); }};
};
const spin = () => new Promise(resolve => setImmediate(resolve));
async function until(read) {
  for(let i=0;i<250;i++){if(read()) return; await spin();}
  assert.fail('condition did not settle');
}
class Locks {
  held = false;
  waiting = [];
  request(name, opts, fn) {
    if (typeof opts==='function') {fn=opts; opts={};}
    if (this.held && opts.ifAvailable) return Promise.resolve().then(()=>fn(null));
    return new Promise((resolve,reject)=>{
      this.waiting.push(()=>{
        this.held=true;
        Promise.resolve().then(()=>fn({name})).then(resolve,reject).finally(()=>{
          this.held=false;
          this.waiting.shift()?.();
        });
      });
      if (!this.held) this.waiting.shift()();
    });
  }
}
function harness(chromium=false, initial={}) {
  const data=structuredClone(initial.records ?? {}), grants=new Set(initial.grants ?? (chromium?['webRequest']:[]));
  const prompts=[], removed=[], locks=new Locks();
  const events={added:event(),removed:event(),storage:event(),message:event()}, transfers={busy:false};
  const update=(key,value)=>{
    const oldValue=data[key];
    if(value===undefined)delete data[key];else data[key]=structuredClone(value);
    events.storage.emit({[key]:{oldValue,newValue:value}},'local');
  };
  const state={inGesture:false,decision:null};
  const api={
    i18n:{getUILanguage:()=> 'en'}, extension:{inIncognitoContext:false},
    runtime:{id:'fixture',getURL:p=>'extension://fixture/'+p,onStartup:event(),onMessage:events.message,
      getManifest:()=>({permissions:chromium?['webRequest']:[],background:chromium?{service_worker:'worker.js'}:{}}),
      sendMessage:msg=>new Promise(resolve=>events.message.emit(msg,{id:'fixture',url:'extension://fixture/auto.html'},resolve))},
    storage:{onChanged:events.storage,local:{
      async get(keys){return Object.fromEntries([].concat(keys).filter(k=>k in data).map(k=>[k,structuredClone(data[k])]));},
      async set(values){for(const [k,v] of Object.entries(values))update(k,v);},
      async remove(k){update(k,undefined);}
    }},
    permissions:{onAdded:events.added,onRemoved:events.removed,
      async contains(details){return Object.values(details).flat().every(k=>grants.has(k));},
      async remove(details){removed.push(...Object.values(details).flat()); for(const k of Object.values(details).flat())grants.delete(k); events.removed.emit(details);return true;},
      request(details){
        assert.ok(state.inGesture, 'permission request lost the second trusted user gesture');
        prompts.push(structuredClone(details));
        const grant=(raw=details)=>{for(const k of Object.values(raw).flat())grants.add(k);events.added.emit(raw);};
        if(state.decision)return state.decision(grant);
        grant();return Promise.resolve(true);
      }
    },
    downloads:{onCreated:event(),onChanged:event()},
    webRequest:{onBeforeRequest:event(),onBeforeRedirect:event(),onHeadersReceived:event()}
  };
  const globals={browser:api,URL,TextEncoder,crypto:{randomUUID},navigator:{locks},
    setTimeout:(fn,ms)=>setTimeout(fn,ms).unref(),clearTimeout};
  function load(ctx,file){vm.runInContext(fs.readFileSync(path.join(__dirname,'../src',file),'utf8'),ctx,{filename:file});}
  const bg=vm.createContext({...globals});
  for(const file of ['core.js','auto-policy.js','auto-permissions.js'])load(bg,file);
  // No browser downloads or native host are needed to exercise a settings transaction.
  bg.LiquidAutoCapture={key:ticketKey,historyKey:'history',Native:class {},Transfers:class {
    constructor(){return Object.assign(transfers,{async read(){return data[ticketKey];},async recover(){}});}
  }};
  load(bg,'auto-background.js');
  function page() {
    const nodes=new Map(), events={};
    function element() {
      return {value:'',children:[],focus(){},replaceChildren(...children){this.children=children;},
        append(...nodes){this.children.push(...nodes);},events:{},classList:{add(){},remove(){}},
        addEventListener(name,fn){this.events[name]=fn;}};
    }
    function node(id) {
      if(!nodes.has(id))nodes.set(id,element());
      return nodes.get(id);
    }
    const document={documentElement:{},getElementById:node,createElement:element,querySelectorAll:()=>{
      const collect=n=>[n,...n.children.flatMap(collect)];
      return [...nodes.values()].flatMap(collect);
    }};
    const ctx=vm.createContext({...globals,document,addEventListener:(name,fn)=>events[name]=fn});
    for(const file of ['i18n.js','messages.js','auto-policy.js','auto-permissions.js','auto-settings.js'])load(ctx,file);
    const fire=(id,kind='click')=>{
      state.inGesture=true;
      try{return node(id).events[kind]({preventDefault(){}});}finally{state.inGesture=false;}
    };
    return {node,fire,document,language(code){api.i18n.getUILanguage=()=>code;events.languagechange();},
      submit(origin){node('origin').value=origin;return fire('rule','submit');}};
  }
  return {page,data,grants,prompts,removed,locks,api,transfers,state,update};
}

for (const chromium of [false,true]) test((chromium?'Chromium':'Firefox')+' reviews existing rule before a prompt and requests only missing optional scopes',async()=>{
  const f=harness(chromium), page=f.page();
  await until(()=>!f.locks.held);
  f.grants.add('downloads');
  const save=page.submit(site);
  await until(()=>page.node('grant').hidden===false);
  assert.equal(f.prompts.length,0);
  page.fire('grant'); await save;
  assert.equal(f.data[ruleKey].origin,site);
  assert.deepEqual(f.prompts,[{permissions:chromium?[]:['webRequest'],origins:[site+'/*']}]);
  await page.submit(other);
  assert.match(page.node('review').textContent,/Turn off/);
  assert.equal(f.prompts.length,1);
  await page.fire('disable');
  assert.ok(f.grants.has('downloads'));
  assert.equal(f.grants.has('webRequest'),chromium);
  assert.deepEqual([...f.grants].filter(k=>k.includes('://')),[]);
});
test('denial after partial grant rolls back only new access; previous origin grant survives',async()=>{
  const f=harness(), p=f.page(); await until(()=>!f.locks.held);
  f.grants.add(site+'/*');
  f.state.decision=grant=>{grant({permissions:['downloads']});return false;};
  const done=p.submit(site); await until(()=>p.node('grant').hidden===false);
  p.fire('grant');await done;
  assert.equal(f.data[ruleKey],undefined);
  assert.deepEqual([...f.grants],[site+'/*']);
  assert.deepEqual(f.removed,['downloads']);
  assert.match(p.node('review').textContent,/did not grant/);
});
test('one window reviews at a time and a second click cannot issue another prompt',async()=>{
  const f=harness(), a=f.page(), b=f.page();await until(()=>!f.locks.held);
  let finish;
  f.state.decision=grant=>new Promise(resolve=>{finish=()=>{grant();resolve(true);};});
  const saving=a.submit(site);await until(()=>a.node('grant').hidden===false);
  a.fire('grant');a.fire('grant');await a.submit(other);await b.submit(other);
  assert.equal(f.prompts.length,1);assert.match(b.node('review').textContent,/Another tab/);
  finish();await saving;
  assert.equal(f.data[ruleKey].origin,site);
  assert.ok(!f.grants.has(other+'/*'));
});
test('busy before review prompts nobody and a ticket appearing during a prompt retains only its recovery scopes',async()=>{
  const f=harness(), p=f.page(); await until(()=>!f.locks.held);
  f.transfers.busy=true; await p.submit(site);
  assert.equal(f.prompts.length,0);assert.match(p.node('review').textContent,/capture is in progress/);
  f.transfers.busy=false;
  f.state.decision=grant=>{grant();f.update(ticketKey,{url:other+'/asset',step:'active'});return true;};
  const saving=p.submit(site);await until(()=>p.node('grant').hidden===false);p.fire('grant');await saving;
  assert.equal(f.data[ruleKey],undefined);
  assert.ok(f.grants.has('downloads'));assert.ok(!f.grants.has(site+'/*'));
  f.update(ticketKey,undefined);
  await until(()=>!f.grants.size);
});
test('cancel before requesting keeps previous grants and releases the review for another tab',async()=>{
  const f=harness(), p=f.page();await until(()=>!f.locks.held);
  const done=p.submit(site);await until(()=>p.node('grant').hidden===false);
  f.grants.add('downloads');p.fire('cancel');await done;
  assert.deepEqual(f.prompts,[]);assert.deepEqual([...f.grants],['downloads']);
  const b=f.page(), next=b.submit(other);await until(()=>b.node('grant').hidden===false);
  b.fire('grant');await next;assert.equal(f.data[ruleKey].origin,other);
});

test('restarted worker rolls back an abandoned review without removing pregranted or unrelated origins',async()=>{
  const otherHost=other+'/*';
  const f=harness(false,{records:{liquidAutomaticPermissionReview:{
    id:randomUUID(),target:{origin:site,excluded:[]},request:{permissions:['webRequest'],origins:[site+'/*']}
  }},grants:['downloads','webRequest',site+'/*',otherHost]});
  await until(()=>!f.data.liquidAutomaticPermissionReview && !f.grants.has(site+'/*'));
  assert.deepEqual([...f.grants],['downloads',otherHost]);
  assert.equal(f.data[ruleKey],undefined);
});
test('already granted complete scope never opens a prompt and remains available on disable',async()=>{
  const f=harness(true,{grants:['downloads','webRequest',site+'/*']}),p=f.page();
  await until(()=>!f.locks.held);
  const done=p.submit(site);await until(()=>p.node('grant').hidden===false);
  p.fire('grant');await done;
  assert.equal(f.data[ruleKey].origin,site);
  assert.equal(f.prompts.length,0);await p.fire('disable');
  assert.deepEqual([...f.grants],['downloads','webRequest',site+'/*']);
});

test('site access granted outside a waiting review is retained without opening a prompt',async()=>{
  const f=harness(),p=f.page();await until(()=>!f.locks.held);
  const done=p.submit(site);await until(()=>p.node('grant').hidden===false);
  f.grants.add(site+'/*');f.api.permissions.onAdded.emit({origins:[site+'/*']});await done;
  assert.deepEqual(f.prompts,[]);assert.deepEqual([...f.grants],[site+'/*']);
  assert.equal(f.data.liquidAutomaticPermissionReview,undefined);
});

test('changing locale during review preserves the proposed origin, exclusions and explicit permission gesture',async()=>{
  const f=harness(), p=f.page();
  await until(()=>!f.locks.held);
  p.node('paths').value='/internal/\n/team/';
  const pending=p.submit(site);
  await until(()=>p.node('grant').hidden===false);
  const grant=p.node('grant');
  p.language('ar-EG');
  assert.equal(p.document.documentElement.dir,'rtl');
  assert.equal(p.document.documentElement.lang,'ar');
  assert.equal(p.node('grant'),grant);
  assert.match(grant.textContent,/\p{Script=Arabic}/u);
  assert.equal(p.node('review').textContent.split(site).length,2);
  assert.equal(p.node('origin').value,site);
  assert.equal(p.node('paths').value,'/internal/\n/team/');
  assert.equal(p.node('origin').readOnly,true);
  assert.equal(f.prompts.length,0);
  assert.equal(f.data[ruleKey],undefined);
  p.fire('grant'); await pending;
  assert.equal(f.prompts.length,1);
  assert.equal(f.data[ruleKey].origin,site);
  assert.deepEqual(f.data[ruleKey].excluded,['/internal/','/team/']);
  p.language('de-AT');
  assert.equal(p.document.documentElement.dir,'ltr');
  assert.equal(p.node('review').textContent,'');
  assert.match(p.node('rule-status').textContent,/Aktiv/);
  assert.equal(f.prompts.length,1);
});

test('settings expose only valid receipt IDs and localize recovery while retaining the original action',async()=>{
  const privateURL='https://example.org/secret',capture_id=randomUUID(),job_id=randomUUID();
  const f=harness(false,{records:{
    [ticketKey]:{step:'releasing',capture_id,job_id,binding_id:privateURL,url:privateURL},
    history:[{capture_id,job_id,result:'liquid',url:privateURL},{capture_id:privateURL,result:'liquid'},
      {capture_id,result:'unknown'},null]
  }});
  const view=await f.api.runtime.sendMessage({op:'get'});
  assert.equal(JSON.stringify(view).includes(privateURL),false);
  assert.deepEqual(structuredClone(view.history),[{capture_id,job_id,result:'liquid'}]);
  const p=f.page();
  await until(()=>p.node('history').children.length===1);
  assert.ok(p.node('ids').textContent.includes(capture_id));
  assert.equal(p.node('browser').hidden,false);
  assert.match(p.node('stage').textContent,/release/);
  p.language('ar');
  const [result,id,job]=p.node('history').children[0].children;
  assert.match(result.textContent,/\p{Script=Arabic}/u);
  assert.match(p.node('stage').textContent,/\p{Script=Arabic}/u);
  assert.equal(id.dir,'ltr');
  assert.equal(id.textContent,capture_id);
  assert.ok(job.textContent.includes(job_id));
  assert.equal(p.node('browser').hidden,false);
  assert.equal(f.prompts.length,0);
});
