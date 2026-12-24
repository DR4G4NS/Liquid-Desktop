'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),{randomUUID}=require('node:crypto');
require('../src/core.js');require('../src/context.js');
const {Candidates,route,menuId,maxCandidates,lifetimeMs,clicked}=LiquidContext;
function lab(){
  const urls=[],failures=[],badges=[];
  let clock=12;
  const candidates=new Candidates({uuid:randomUUID,now:()=>clock});
  const popup='moz-extension://test/popup.html';
  const api={tabs:{create:async({url})=>{urls.push(url);}},runtime:{getURL:()=>popup},
    action:{setBadgeText:async value=>badges.push(value)},storage:{session:{set:async value=>failures.push(value)}}};
  const click=(info,tab={incognito:false})=>clicked(api,candidates,{menuItemId:menuId,...info},tab);
  return {api,candidates,urls,failures,badges,popup,click,advance:()=>clock+=lifetimeMs};
}
test('only explicit clicked link enters review, without exposing its URL in tab address',async()=>{
  const l=lab(),linkUrl='https://example.test/%2F?k=private#here';
  await l.click({linkUrl,pageUrl:'https://other/',srcUrl:'data:ignored',selectionText:'secret'});
  assert.equal(l.urls.length,1);const parsed=route(l.urls[0],l.popup);
  assert.equal(parsed.kind,'candidate');assert.ok(!l.urls[0].includes('private'));
  assert.equal(l.candidates.take(parsed.id),linkUrl);assert.throws(()=>l.candidates.take(parsed.id),/candidate_expired/);
});
test('unsupported or malformed multi-link context opens public issue only',async()=>{
  const l=lab();
  for(const linkUrl of ['ftp://private@x/','mailto:secret','https://x/\nhttps://y/']) await l.click({linkUrl});
  assert.deepEqual(l.urls.map(s=>route(s,l.popup)?.code),['unsupported_source','unsupported_source','invalid_text']);
  assert.equal(l.candidates.items.size,0);
});
test('incognito, other menu and missing tab ignored',async()=>{
  const l=lab();await l.click({linkUrl:'https://x/'},{incognito:true});await l.click({menuItemId:'other'});await l.click({},null);
  assert.deepEqual(l.urls,[]);assert.equal(l.candidates.items.size,0);
});
test('expiry, capacity and denied new tab preserve an actionable public outcome',async()=>{
  const l=lab();for(let i=0;i<=maxCandidates;i++) await l.click({linkUrl:'http://x/'});
  assert.equal(l.urls.length,maxCandidates+1);assert.equal(route(l.urls.at(-1),l.popup).code,'candidate_capacity');
  l.advance();for(const item of l.urls.slice(0,-1))assert.throws(()=>l.candidates.take(route(item,l.popup).id),/candidate_expired/);
  l.api.tabs.create=async()=>{throw Error('denied');};await l.click({linkUrl:'http://x/?token=private'});
  assert.deepEqual(l.failures,[{liquidMenuIssue:'candidate_tab_failed'}]);assert.deepEqual(l.badges,[{text:'!'}]);assert.equal(l.candidates.items.size,0);
});
test('only exact extension document and supported fragments are authorized',()=>{
  const {popup}=lab();
  for(const url of [popup+'x',popup+'#candidate=no',popup+'?x#issue=invalid_text','https://unrelated/',popup+'#issue=secret'])
    assert.equal(route(url,popup),null);
  assert.equal(route(popup,popup).kind,'popup');
});
