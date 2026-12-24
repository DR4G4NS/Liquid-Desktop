'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),vm=require('node:vm');
require('../src/core.js');require('../src/page-scan.js');
const {budget,inspectDocument,Scanner}=LiquidPageScan;
const source='https://files.example.test/public/index.html';
const anchor=href=>({name:'a',attrs:{href}});
function inspect(entries,{url=source,base=url,expected=url,clock=0,expiry=Date.now()+5000,frame=false}={}) {
  let i=0;
  const top={};
  const document={baseURI:base,createTreeWalker:()=>({
    nextNode(){
      const row=entries[i++];
      if(!row)return null;
      return {localName:row.name,namespaceURI:row.namespace??'http://www.w3.org/1999/xhtml',
        getAttribute:key=>row.attrs?.[key]??null,get value(){throw Error('must not read form values');},
        get textContent(){throw Error('must not read unbounded page text');}};
    }
  })};
  const sandbox={expected,expiry,budget,document,window:top,Date,URL,TextEncoder,NodeFilter:{SHOW_ELEMENT:1},
    location:new URL(url),performance:{now:()=>typeof clock==='function'?clock():clock}};
  top.top=frame?{}:top;
  return JSON.parse(JSON.stringify(vm.runInNewContext('('+inspectDocument+')(expected,expiry,budget)',sandbox)));
}
test('public top frame resolves ordinary HTML anchors and preserves distinct queries',()=>{
  const r=inspect([anchor('a%2Fb?q=x%2By'),anchor('a%2Fb?q=x%2By'),anchor('a%2Fb?q=x+y'),
    anchor('ftp://x/y'),anchor('https://user@x/a'),anchor('#same'),anchor('/a#fragment'),anchor('/auth/session'),
    {name:'a',namespace:'http://www.w3.org/2000/svg',attrs:{href:'/not-html'}},{name:'iframe'}]);
  assert.deepEqual(r.links,['https://files.example.test/public/a%2Fb?q=x%2By','https://files.example.test/public/a%2Fb?q=x+y']);
  assert.equal(r.duplicates,1);assert.equal(r.skipped,5);
});
for(const entry of [{name:'input',attrs:{type:'password'}},{name:'input',attrs:{autocomplete:'section-id current-password'}},
  {name:'form',attrs:{action:'/%6Cogin'}}]) test('late authentication control discards earlier links '+JSON.stringify(entry),()=>{
    assert.deepEqual(inspect([anchor('/earlier'),entry]),{ok:false,code:'scan_private_page'});
  });
for(const opt of [{frame:true},{expected:source+'?changed'},{url:'https://user@example.test/public'},{url:'https://x/account/details'},{base:'https://x/oauth2/start'},{url:'https://accounts.example.test/'},{url:source+'?access%5Ftoken=secret'}])
  test('unsafe or changed scope rejected '+JSON.stringify(opt),()=>assert.equal(inspect([anchor('/a')],opt).code,'scan_private_page'));
test('no partial list after time, node, count, URL or total-byte budget',()=>{
  assert.equal(inspect([anchor('/a')],{expiry:0}).code,'scan_timeout');
  let time=0;assert.equal(inspect([anchor('/a')],{clock:()=>time+=budget.milliseconds}).code,'scan_timeout');
  assert.ok(inspect(Array(budget.nodes).fill({name:'p'})).ok);
  assert.deepEqual(inspect([anchor('/a'),...Array(budget.nodes).fill({name:'p'})]),{ok:false,code:'scan_limits'});
  const urls=Array.from({length:128},(_,i)=>anchor('/f'+i));assert.equal(inspect(urls).links.length,128);
  assert.equal(inspect([...urls,anchor('/129')]).code,'scan_limits');
  assert.equal(inspect([anchor('x'.repeat(budget.urlBytes+1))]).code,'scan_limits');
  assert.equal(inspect(Array.from({length:8},(_,i)=>anchor('/'+('x'.repeat(7200))+i))).code,'scan_limits');
});
test('scanner injects once into only frame zero and correlates the source',async()=>{
  const args=[];let release;const waiting=new Promise(r=>release=r);
  const api={tabs:{query:async()=>[{id:8,url:source}]},scripting:{executeScript:async(arg)=>{
    args.push(arg);await waiting;return [{frameId:0,result:inspect([anchor('/a')])}];}}};
  const scanner=new Scanner(api),r=scanner.scan();
  assert.equal((await scanner.scan()).code,'busy');release();
  assert.equal((await r).links[0],'https://files.example.test/a');
  assert.equal(args.length,1);assert.deepEqual(args[0].target,{tabId:8,frameIds:[0]});
  api.scripting.executeScript=async()=>[{frameId:0,result:{...inspect([anchor('/a')]),source:'https://other'}}];
  assert.equal((await scanner.scan()).code,'scan_unavailable');
});
test('internal pages, missing activeTab and incognito never inject',async()=>{
  for(const tab of [{id:8,url:source,incognito:true},{id:8,url:'about:blank'},{id:8},{url:source}]) {
    const scanner=new Scanner({tabs:{query:async()=>[tab]},scripting:{executeScript:()=>assert.fail('injected')}});
    assert.equal((await scanner.scan()).code,'scan_unavailable');
  }
});
