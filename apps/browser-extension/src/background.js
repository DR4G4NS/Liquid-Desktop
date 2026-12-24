'use strict';
const api = globalThis.browser ?? globalThis.chrome;
const {Controller,keysAre,isUuid,CaptureError} = LiquidCapture;
const controller = new Controller({storage:api.storage.local,connect:()=>openLiquidPort(api.runtime),uuid:()=>crypto.randomUUID()});
const candidates=new LiquidContext.Candidates({uuid:()=>crypto.randomUUID()});
const menu=api.contextMenus;
const scanner=new LiquidPageScan.Scanner(api);
const menuTitle = () => LiquidI18n.menuTitle(api.i18n.getUILanguage());
api.runtime.onInstalled.addListener(()=>{
  menu.create({id:LiquidContext.menuId,title:menuTitle(),contexts:['link']});
});
// The menus can outlive a worker. Refresh their caption without recreating
// them or changing which links they apply to.
function localizeMenu() {
  menu.update(LiquidContext.menuId,{title:menuTitle()})?.catch(()=>{});
}
api.runtime.onStartup.addListener(localizeMenu);
globalThis.addEventListener('languagechange',localizeMenu);
menu.onClicked.addListener((info,tab)=>LiquidContext.clicked(api,candidates,info,tab));
async function menuIssue() {
  const {liquidMenuIssue}=await api.storage.session.get('liquidMenuIssue');
  if (liquidMenuIssue !== 'candidate_tab_failed') return {ok:true};
  await api.storage.session.remove('liquidMenuIssue');
  await api.action.setBadgeText({text:''});
  return {ok:false,code:liquidMenuIssue};
}
function validCommand(message) {
  switch (message?.op) {
    case 'menu_issue': case 'state': case 'check': return keysAre(message,['op']);
    case 'prepare': return keysAre(message,['op','text']) && typeof message.text === 'string';
    case 'retry': return keysAre(message,['op','capture_id']) && isUuid(message.capture_id);
    case 'close': return keysAre(message,['op','capture_id','confirmed']) && message.confirmed === true && isUuid(message.capture_id);
    default: return false;
  }
}
api.runtime.onMessage.addListener((message,sender,respond) => {
  const page=LiquidContext.route(sender.url,api.runtime.getURL('popup.html'));
  if (sender.id !== api.runtime.id || !page || sender.tab?.incognito) return false;
  if (message?.op==='scan_page') {
    // Only a real toolbar popup may invoke the temporary activeTab grant.
    // The menu's extension tab can review a single explicit link.
    if (sender.tab || page.kind!=='popup' || !keysAre(message,['op'])) {
      respond({ok:false,code:'scan_unavailable'}); return false;
    }
    scanner.scan().then(respond,()=>respond({ok:false,code:'scan_unavailable'}));
    return true;
  }
  if (message?.op==='take_candidate') {
    if (page.kind!=='candidate' || !sender.tab || !keysAre(message,['op','id']) || message.id!==page.id) {
      respond({ok:false,code:'invalid_request'});return false;
    }
    try { respond({ok:true,text:candidates.take(page.id)}); }
    catch { respond({ok:false,code:'candidate_expired'}); }
    return false;
  }
  if (!validCommand(message)) { respond({ok:false,code:'invalid_request'}); return false; }
  const task = message.op === 'state' ? controller.overview() : message.op==='menu_issue' ? menuIssue() : controller.act(message);
  task.then(respond,error => respond({ok:false,code:error instanceof CaptureError ? error.code : 'storage_failed'}));
  return true;
});
