'use strict';
const api = globalThis.browser ?? globalThis.chrome;
const write = LiquidI18n.bind(api,document);
const byId = id => document.getElementById(id);
let initializing = true, localBusy = false, remoteBusy = false, stateLoaded = false, sequence = 0, timer, busySince = 0;
let lastModel = '';
function status(key, error = false) {
  write(byId('status'),key);
  byId('status').classList.toggle('error',error);
}
function controls() {
  for (const button of document.querySelectorAll('button')) button.disabled = initializing || localBusy || remoteBusy || !stateLoaded;
  byId('links').readOnly = initializing || localBusy;
  if (!byId('chooser').hidden && !byId('options').querySelector('input:checked')) byId('use').disabled=true;
}
function child(parent,tag,text) {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  parent.append(node);
  return node;
}
function button(parent,label,callback) {
  const node = write(child(parent,'button'),label);
  node.type = 'button';
  node.addEventListener('click',callback);
  return node;
}
function render(model) {
  for (const key of ['pending','receipts','closed']) {
    const parent = byId(key);
    parent.replaceChildren();
    if (model[key].length === 0) write(child(parent,'p'),'none');
    for (const item of model[key]) {
      const article = child(parent,'article');
      child(article,'code',item.batch_id ?? item.capture_id).dir='ltr';
      if (key === 'receipts') {
        write(child(article,'p'),'receipt',{count:item.entries,invalid:item.invalid_entries,accepted:item.accepted_entries});
      } else if (key === 'closed') write(child(article,'p'),item.code);
      else {
        write(child(article,'p'),item.status === 'pending' ? 'pending_note' : item.status);
        if (['batch_removed','idempotency_conflict'].includes(item.status)) {
          const opener = button(article,'close',() => {
            opener.hidden = true;
            const confirm = child(article,'div');
            write(child(confirm,'p'),'explain');
            button(confirm,'confirm',()=>act({op:'close',capture_id:item.capture_id,confirmed:true})).focus();
            button(confirm,'cancel',()=>{confirm.remove();opener.hidden=false;opener.focus();});
          });
        } else button(article,'retry',()=>act({op:'retry',capture_id:item.capture_id}));
      }
    }
  }
  byId('closed-section').hidden = model.closed.length === 0;
}
async function refresh() {
  const index = ++sequence;
  clearTimeout(timer);
  try {
    const reply = await api.runtime.sendMessage({op:'state'});
    if (index !== sequence) return;
    if (!reply?.ok) { stateLoaded=false;status(reply?.code ?? 'storage_failed',true);return; }
    stateLoaded=true;remoteBusy=reply.busy;
    const model = {pending:reply.pending,receipts:reply.receipts,closed:reply.closed};
    const fingerprint = JSON.stringify(model);
    if (fingerprint !== lastModel) { render(model); lastModel=fingerprint; }
    if (remoteBusy && !localBusy) {
      busySince ||= Date.now();
      if (Date.now()-busySince < 75000) timer=setTimeout(refresh,250);
      else status('busy',true);
    } else if (!remoteBusy) busySince=0;
  } catch {
    if (index === sequence) { stateLoaded=false;status('transport_error',true); }
  } finally {
    if (index === sequence) controls();
  }
}
async function act(command) {
  if (initializing || localBusy || remoteBusy || !stateLoaded) return;
  localBusy=true;controls();status('working');
  try {
    const reply=await api.runtime.sendMessage(command);
    if (command.op === 'prepare' && (reply?.receipt || reply?.pending_id)) byId('links').value='';
    if (reply?.ok) status(reply.receipt ? 'saved' : reply.closed ? 'done' : 'ready');
    else status(reply?.code ?? 'invalid_response',true);
  } catch {
    status('outcome_unknown',true);
    // A lost popup reply may follow a durable ACK. Require the user to inspect
    // pending captures and receipts before entering another preparation.
    if (command.op === 'prepare') byId('links').value='';
  } finally { localBusy=false;await refresh(); }
}
byId('form').addEventListener('submit',event=>{event.preventDefault();void act({op:'prepare',text:byId('links').value});});
byId('check').addEventListener('click',()=>act({op:'check'}));
api.storage.onChanged.addListener((_change,area)=>{if (area==='local'&&!localBusy) void refresh();});
let scanLinks=[];
function closeSelection() {
  scanLinks=[];
  write(byId('scope'),null);
  write(byId('count'),null);
  document.body.classList.remove('choosing');
  byId('chooser').hidden=true;
  for (const label of byId('options').querySelectorAll('label')) label.remove();
}
function picked() {
  return Array.from(byId('options').querySelectorAll('input:checked'),input=>scanLinks[Number(input.value)]);
}
function updatePick() {
  write(byId('count'),'selected',{selected:picked().length,total:scanLinks.length});
  controls();
}
byId('scan').addEventListener('click',async()=>{
  if (localBusy || remoteBusy) return;
  closeSelection();localBusy=true;controls();
  try {
    const reply=await api.runtime.sendMessage({op:'scan_page'});
    if (!reply?.ok) { status(reply?.code ?? 'scan_unavailable',true);return; }
    if (!reply.links.length) { status('no_candidates');return; }
    scanLinks=reply.links;
    write(byId('scope'),'scope',{origin:reply.source,skipped:reply.skipped,duplicates:reply.duplicates});
    for (const [index,link] of scanLinks.entries()) {
      const label=child(byId('options'),'label');
      const box=child(label,'input');
      box.type='checkbox';box.value=String(index);
      child(label,'span',link).dir='ltr';
    }
    document.body.classList.add('choosing');
    byId('chooser').hidden=false;
    updatePick();byId('options').querySelector('input').focus();status('choose');
  } catch {status('scan_unavailable',true);}
  finally {localBusy=false;controls();}
});
byId('options').addEventListener('change',updatePick);
byId('discard').addEventListener('click',()=>{closeSelection();byId('scan').focus();});
byId('use').addEventListener('click',()=>{
  const editor=byId('links'),values=picked();
  if (!values.length) return;
  const prefix=editor.value;
  const combined=prefix+(prefix && !prefix.endsWith('\n')?'\n':'')+values.join('\n');
  if (new TextEncoder().encode(combined).length>49152 || combined.split(/\r?\n/).filter(l=>l.trim()).length>128) {
    status('scan_limits',true);return;
  }
  editor.value=combined;closeSelection();editor.focus();status('added');
});
async function initialize() {
  await refresh();
  const fragment=location.hash.slice(1);
  try {
    if (!stateLoaded) return;
    // getCurrent resolves to undefined for the browser action and to a Tab
    // for the review document opened by the context menu.
    if (!fragment) {
      const ownTab=await api.tabs.getCurrent();
      byId('page-links').hidden=!!ownTab;
      if (ownTab) document.body.classList.add('in-tab');
    } else document.body.classList.add('in-tab');
    if (fragment.startsWith('candidate=')) {
      const reply=await api.runtime.sendMessage({op:'take_candidate',id:fragment.slice(10)});
      if (reply?.ok && typeof reply.text==='string') {
        byId('links').value=reply.text;byId('links').focus();status('candidate_ready');
      } else status(reply?.code ?? 'candidate_expired',true);
    } else if (fragment.startsWith('issue=')) status(fragment.slice(6),true);
    else {
      const reply=await api.runtime.sendMessage({op:'menu_issue'});
      if (reply && !reply.ok) status(reply.code,true);
    }
  } catch {status('transport_error',true);}
  finally {initializing=false;controls();}
}
void initialize();
