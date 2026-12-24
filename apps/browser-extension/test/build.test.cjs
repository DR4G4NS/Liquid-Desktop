'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),os=require('node:os'),crypto=require('node:crypto'),{spawnSync}=require('node:child_process');
const vm=require('node:vm');
const root=path.join(__dirname,'..'),identity=require('../development-identity.json');
for(const kind of ['chromium','firefox']) test(kind+' build fixes identity, minimal permissions and native background',t=>{
  const home=fs.mkdtempSync(path.join(os.tmpdir(),'liquid-addon-'));t.after(()=>fs.rmSync(home,{recursive:true,force:true}));
  const out=path.join(home,'addon'),args=[path.join(root,'build.cjs'),kind,out];
  assert.equal(spawnSync(process.execPath,args).status,0);
  const m=JSON.parse(fs.readFileSync(path.join(out,'manifest.json')));
  assert.equal(m.version,require('../package.json').version);
  assert.deepEqual(m.action.default_icon,m.icons);
  for (const size of [16,32,48,128]) {
    const png=fs.readFileSync(path.join(out,m.icons[size]));
    assert.equal(png.readUInt32BE(0),0x89504e47);
    assert.equal(png.readUInt32BE(16),size);
    assert.equal(png.readUInt32BE(20),size);
  }
  const read=name=>fs.readFileSync(path.join(out,name),'utf8');
  assert.ok(fs.statSync(path.join(out,'messages.js')).size);
  for (const page of ['popup.html','auto.html']) {
    const files=[...read(page).matchAll(/<script src="([^"]+)"/g)].map(m=>m[1]);
    assert.deepEqual(files.slice(0,2),['i18n.js','messages.js']);
    for (const file of files) assert.ok(fs.statSync(path.join(out,file)).size);
  }
  exerciseMenu(m,read);
  const base=['nativeMessaging','storage','contextMenus','activeTab','scripting','alarms'];
  assert.deepEqual(m.permissions,kind==='chromium'?[...base,'webRequest']:base);assert.equal(m.incognito,'not_allowed');assert.equal(m.host_permissions,undefined);
  assert.deepEqual(m.optional_permissions,kind==='chromium'?['downloads']:['downloads','webRequest']);
  assert.deepEqual(m.optional_host_permissions,['http://*/*','https://*/*']);
  if (kind==='chromium') {
    const hex=crypto.createHash('sha256').update(Buffer.from(m.key,'base64')).digest('hex').slice(0,32);
    assert.equal(identity.chromium_id,hex.replace(/./g,d=>String.fromCharCode(97+parseInt(d,16))));
    assert.deepEqual(m.background,{service_worker:'worker.js'});
  } else { assert.equal(m.browser_specific_settings.gecko.id,identity.firefox_addon_id);assert.equal(m.background.service_worker,undefined); }
  assert.notEqual(spawnSync(process.execPath,args).status,0);assert.ok(fs.statSync(path.join(out,m.action.default_popup)).size);
});

// Load the complete packaged worker or event page with only a stand-in for
// browser services. No DOM, network, installed extension or language catalog.
function exerciseMenu(manifest,read) {
  const menus=[],updates=[],listeners={},noop={addListener(){}},startup=[];
  let language='es-MX';
  const api={
    i18n:{getUILanguage:()=>language},
    contextMenus:{onClicked:noop,create:menu=>menus.push(structuredClone(menu)),
      update:(id,fields)=>updates.push([id,structuredClone(fields)]) && Promise.resolve()},
    runtime:{onMessage:noop,getManifest:()=>manifest,
      onInstalled:{addListener:fn=>listeners.install=fn},onStartup:{addListener:fn=>startup.push(fn)}},
    storage:{onChanged:noop,local:{async get(){return {};}}},
    permissions:{onAdded:noop,onRemoved:noop}
  };
  const worker=manifest.background.service_worker;
  const load=file=>vm.runInContext(read(file),ctx,{filename:file});
  const ctx=vm.createContext({[worker?'chrome':'browser']:api,navigator:{},clearTimeout,setTimeout,
    addEventListener:(name,fn)=>listeners[name]=fn,importScripts:(...files)=>files.forEach(load)});
  if (worker) load(worker);
  else manifest.background.scripts.forEach(load);
  assert.equal(ctx.LiquidMessages,undefined);
  listeners.install();
  assert.deepEqual(menus,[{id:'liquid-review-link',contexts:['link'],title:'Descargar con Liquid…'}]);
  language='ar';
  for(const fn of startup) fn();
  language='ja-JP';listeners.languagechange();
  assert.equal(menus.length,1);
  assert.deepEqual(updates,[['liquid-review-link',{title:'تنزيل عبر Liquid…'}],
    ['liquid-review-link',{title:'Liquid でダウンロード…'}]]);
}

test('UTF-8 sources with CRLF produce the same packages as LF, including the original PNG bytes',t=>{
  const home=fs.mkdtempSync(path.join(os.tmpdir(),'liquid-addon-'));
  t.after(()=>fs.rmSync(home,{recursive:true,force:true}));
  const copy=path.join(home,'apps','browser-extension'),src=path.join(copy,'src');
  fs.mkdirSync(src,{recursive:true});
  fs.mkdirSync(path.join(home,'design'));
  fs.copyFileSync(path.join(root,'../../design/liquid.ico'),path.join(home,'design/liquid.ico'));
  for(const file of ['build.cjs','development-identity.json','package.json'])fs.copyFileSync(path.join(root,file),path.join(copy,file));
  for (const [ending,delimiter] of [['lf','\n'],['crlf','\r\n']]) {
    for(const file of fs.readdirSync(path.join(root,'src')).filter(file=>/\.(js|html|css)$/.test(file))) {
      const text=fs.readFileSync(path.join(root,'src',file),'utf8').replace(/\r?\n/g,delimiter);
      fs.writeFileSync(path.join(src,file),text,'utf8');
    }
    for(const kind of ['chromium','firefox']) {
      const out=path.join(home,kind+'-'+ending);
      const result=spawnSync(process.execPath,[path.join(copy,'build.cjs'),kind,out],{encoding:'utf8'});
      assert.equal(result.status,0,result.stderr);
      for(const file of fs.readdirSync(out)) {
        const payload=fs.readFileSync(path.join(out,file));
        if(!file.endsWith('.png'))assert.ok(!payload.includes(13),kind+' '+file);
        if(ending==='crlf')assert.ok(payload.equals(fs.readFileSync(path.join(home,kind+'-lf',file))),kind+' '+file);
      }
    }
  }
});
