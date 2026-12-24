'use strict';
const {test}=require('node:test');
const assert=require('node:assert/strict');
const path=require('node:path'),fs=require('node:fs'),vm=require('node:vm');
require('../src/i18n.js');
require('../src/messages.js');
const {language,translator,menuTitle}=LiquidI18n;
const read=file=>fs.readFileSync(path.join(__dirname,'../src',file),'utf8');
const locales=['en','es','pt-BR','fr','de','it','ja','ko','zh-Hans','ar'];

test('all ten locales cover the same controls, notices, interpolations and short actions',()=>{
  const keys=Object.keys(LiquidMessages.en).sort();
  const actions=['scan','use','discard','prepare','check','retry','close','cancel','confirm',
    'auto_grant','auto_enable','auto_disable','auto_cancel','auto_browser'];
  const fields=text=>text.match(/\{[^}]*\}/g)?.sort()??[];
  assert.deepEqual(Object.keys(LiquidMessages).sort(),[...locales].sort());
  for(const match of read('popup.html').matchAll(/data-i18n="([^"]+)"/g))assert.ok(keys.includes(match[1]));
  for(const locale of locales) {
    const table=LiquidMessages[locale],text=translator(locale);
    assert.deepEqual(Object.keys(table).sort(),keys);
    assert.equal(text.lang,locale);
    assert.equal(text.dir,locale==='ar'?'rtl':'ltr');
    assert.match(menuTitle(locale),/Liquid/);
    for (const key of keys) {
      const value=table[key];
      assert.ok(value && value===value.trim(),locale+' '+key);
      assert.deepEqual(fields(value),fields(LiquidMessages.en[key]),locale+' '+key);
      assert.doesNotMatch(value,/[<>\u0000-\u001f\u202a-\u202e\u2066-\u2069]/u);
      if(locale!=='en')assert.notEqual(value,LiquidMessages.en[key],locale+' '+key);
      const rendered=text.format(key,{selected:1,total:2,skipped:3,duplicates:4,count:5,
        invalid:6,accepted:7,origin:'https://example.org',job:'0011'});
      assert.doesNotMatch(rendered,/[{}]/);
      if(key!=='invalid_response')assert.notEqual(rendered,table.invalid_response,locale+' '+key);
    }
    const labels=actions.map(key=>text.format(key).normalize().toLocaleLowerCase(locale));
    assert.equal(new Set(labels).size,actions.length,locale);
    for(const key of ['review_grant','review_existing'])assert.ok(table[key].includes(table.auto_grant),locale+' '+key);
  }
  assert.equal(new Set(locales.map(menuTitle)).size,locales.length);
});

test('regional forms, supported scripts and an unknown browser language have a deterministic fallback',()=>{
  for(const [locale,expected] of [['es-MX','es'],['pt_PT','pt-BR'],['zh-CN','zh-Hans'],['zh-SG','zh-Hans'],
    ['zh-Hans-CN','zh-Hans'],['zh-TW','en'],['zh-Hant','en'],['de-AT','de'],['AR-eg','ar'],
    ['fr-CA','fr'],['it-IT','it'],['toString','en'],['__proto__','en'],['xx','en'],[undefined,'en']]) {
    assert.equal(language(locale),expected);
  }
});

test('values are isolated once, control characters are neutralized and bad fields never select a translation',()=>{
  const value='https://example.org/$&<img>{job}\u202e\u2069';
  for(const locale of locales) {
    const {format}=translator(locale);
    assert.ok(format('review_grant',{origin:value}).includes('\u2066https://example.org/$&<img>{job}��\u2069'));
    assert.ok(format('job',{job:'1234-abcd'}).includes('\u20661234-abcd\u2069'));
    assert.ok(format('selected',{selected:12,total:32}).includes('\u2068'+new Intl.NumberFormat(locale).format(12)+'\u2069'));
    for(const [key,values] of [['receipt',{}],['scope',{origin:'https://example.org',skipped:0,duplicates:-1}],
      ['job',{job:'x'.repeat(8193)}],['selected',{selected:'1',total:2}],['__proto__'],['toString'],['<script>']]) {
      assert.equal(format(key,values),LiquidMessages[locale].invalid_response);
    }
  }
});

// Exercise the actual popup script. This small DOM substitute tests control
// state and text sinks. It cannot measure layout or browser accessibility.
function popup(reply) {
  const root={},events={},calls=[],elements=[],byId={};
  let lang='en-US',focused;
  function create(tag) {
    const children=[],listeners={};
    return {
      tag,children,dataset:{},classList:{toggle(){},add(){},remove(){}},
      set innerHTML(_){assert.fail('untrusted HTML sink');},
      set outerHTML(_){assert.fail('untrusted HTML sink');},
      append(node){children.push(node);node.parent=children;},
      remove(){this.parent.splice(this.parent.indexOf(this),1);},
      replaceChildren(){children.length=0;},
      addEventListener:(name,fn)=>listeners[name]=fn,fire:name=>listeners[name](),
      focus(){focused=this;},
      querySelector(query){return this.querySelectorAll(query)[0];},
      querySelectorAll(query){return queryAll(children,query);}
    };
  }
  function queryAll(nodes,query) {
    const [tag,state]=query.split(':');
    const walk=n=>[n,...n.children.flatMap(walk)];
    return nodes.flatMap(walk).filter(n=>(tag==='*'||n.tag===tag)&&(!state||n[state]));
  }
  const document={documentElement:root,body:create('body'),getElementById:id=>byId[id],
    createElement:create,querySelectorAll:query=>queryAll(elements,query)};
  const html=read('popup.html');
  for(const [,tag,attrs] of html.matchAll(/<(\w+)\s+([^>]+)>/g)){
    const node=create(tag),id=attrs.match(/\bid="([^"]+)"/)?.[1];
    node.dataset.i18n=attrs.match(/\bdata-i18n="([^"]+)"/)?.[1];
    node.hidden=attrs.includes('hidden');node.value='';
    if(id)byId[id]=node;
    elements.push(node);
  }
  const browser={i18n:{getUILanguage:()=>lang},tabs:{getCurrent:async()=>undefined},
    storage:{onChanged:{addListener(){}}},runtime:{async sendMessage(msg){calls.push(msg);return reply(msg.op);}}};
  const ctx=vm.createContext({document,location:{hash:''},browser,clearTimeout,TextEncoder,
    addEventListener:(event,listener)=>events[event]=listener});
  for(const [,file] of html.matchAll(/<script src="([^"]+)"/g))vm.runInContext(read(file),ctx,{filename:file});
  return {root,ui:byId,calls,focus:()=>focused,locale(code){lang=code;events.languagechange();}};
}

test('language changes preserve typed links, selection, focus and receipts, and never resubmit a capture',async()=>{
  const source='https://example.org', link=source+'/<img>{job}';
  const model={ok:true,busy:false,pending:[{capture_id:'a',status:'pending'}],closed:[],
    receipts:[{batch_id:'b',entries:32,invalid_entries:2,accepted_entries:3}]};
  const page=popup(op=>({state:model,menu_issue:{ok:true},scan_page:{ok:true,source,links:[link],skipped:1,duplicates:7}}[op]));
  await new Promise(resolve=>setImmediate(resolve));
  const {ui}=page;
  assert.equal(ui.prepare.disabled,false);
  const editor='https://example.org/first';
  ui.links.value=editor;
  await ui.scan.fire('click');
  const input=ui.options.querySelector('input'),label=ui.options.querySelector('span');
  assert.equal(label.textContent,link);
  assert.equal(label.dir,'ltr');
  assert.equal(page.focus(),input);
  assert.equal(ui.use.disabled,true);
  input.checked=true;
  ui.options.fire('change');
  const receipt=ui.receipts.querySelector('p');
  for(const locale of ['ar-EG','fr-CA','ja','es-MX']) {
    page.locale(locale);
    const {dir,format}=translator(locale);
    assert.equal(page.root.dir,dir);
    assert.equal(ui.links.value,editor);
    assert.equal(page.focus(),input);
    assert.equal(ui.use.disabled,false);
    assert.equal(ui.use.textContent,format('use'));
    assert.equal(ui.scope.textContent,format('scope',{origin:source,skipped:1,duplicates:7}));
    assert.equal(ui.count.textContent,format('selected',{selected:1,total:1}));
    assert.equal(receipt.textContent,format('receipt',{count:32,invalid:2,accepted:3}));
    assert.equal(ui.pending.querySelector('button').textContent,format('retry'));
    assert.equal(ui.receipts.querySelector('code').dir,'ltr');
  }
  ui.use.fire('click');
  page.locale('ar');
  assert.equal(ui.links.value,editor+'\n'+link);
  assert.equal(ui.scope.textContent,'');
  assert.equal(ui.count.textContent,'');
  assert.equal(ui.status.textContent,LiquidMessages.ar.added);
  assert.equal(page.focus(),ui.links);
  assert.deepEqual(page.calls.map(msg=>msg.op),['state','menu_issue','scan_page']);
});
