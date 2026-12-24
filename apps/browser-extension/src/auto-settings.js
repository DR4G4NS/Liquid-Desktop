'use strict';
const api=globalThis.browser ?? globalThis.chrome;
const ui = id => document.getElementById(id);
const write = LiquidI18n.bind(api,document);
for (const id of ['title','recent','explain','scope','originLabel','pathLabel','enable','grant','cancel','disable','browser']) {
  write(ui(id),'auto_'+id);
}
async function send(message){const reply=await api.runtime.sendMessage(message);if(!reply?.ok)throw new Error(reply?.code);return reply;}
let working = false, review = null, current = null;
function controls() {
  ui('enable').disabled = working || !current || !!current.active;
  ui('disable').disabled = working || !current?.config;
  ui('origin').readOnly = ui('paths').readOnly = working;
  ui('grant').hidden = ui('cancel').hidden = !review;
  ui('grant').disabled = ui('cancel').disabled = !review || review.requested;
}
function report(error) {
  const code = error?.message;
  const known = ['busy','disable_first','permission','unsupported'];
  write(ui('review'),known.includes(code) ? 'auto_'+code : 'auto_invalid_rule');
  ui('review').classList.add('error');
}
async function refresh(first=false){
 const state=await send({op:'get'});
 if(first&&state.config){ui('origin').value=state.config.origin;ui('paths').value=state.config.excluded.join('\n');}
 current=state;
 if (review && !review.requested && (state.active || state.config && state.config.origin !== review.origin)) {
   review.resolve(state.active ? 'busy' : 'disable_first');
 }
 controls();
 ui('browser').hidden=!state.active;
 if (state.config) write(ui('rule-status'),state.enabled ? 'auto_enabled' : 'auto_inactive',{origin:state.config.origin});
 else write(ui('rule-status'),'auto_disabled');
 write(ui('stage'),state.active ? 'stage_'+state.active : null);
 ui('ids').textContent = state.active ? [state.bindingId,state.captureId,state.jobId].filter(Boolean).join(' · ') : '';
 ui('history').replaceChildren(...state.history.map(row=>{
   const li=document.createElement('li');
   const result=write(document.createElement('span'),'result_'+row.result);
   const id=document.createElement('code');
   id.dir='ltr';
   id.textContent=row.capture_id;
   li.append(result,id);
   if (row.job_id) li.append(write(document.createElement('span'),'job',{job:row.job_id}));
   return li;
 }));
}
ui('rule').addEventListener('submit', async event => {
  event.preventDefault();
  if (working) return;
  working = true;
  controls();
  ui('review').classList.remove('error');
  write(ui('review'),null);
  try {
    if (!navigator.locks) throw new Error('unsupported');
    const target = LiquidAutoPolicy.rule(ui('origin').value.trim(),
      ui('paths').value.split('\n').map(path => path.trim()).filter(Boolean));
    await navigator.locks.request(LiquidAutoPermissions.lock, {ifAvailable:true}, async locked => {
      if (!locked) throw new Error('busy');
      const id = crypto.randomUUID();
      const {request} = await send({op:'prepare', id, ...target});
      try {
        const decision = await new Promise(resolve => {
          review = {id, origin:target.origin, request, requested:false, resolve};
          controls();
          write(ui('review'),LiquidAutoPermissions.any(request) ? 'review_grant' : 'review_existing',
            {origin:target.origin});
          ui('grant').focus();
        });
        if (decision === 'cancel') return;
        if (decision !== 'allow') throw new Error(decision === 'denied' ? 'permission' : decision);
        await send({op:'commit', id});
      } finally {
        // The worker also cleans up on page closure, missing replies or restart.
        await send({op:'cancel', id, requested:review?.requested === true});
        review = null;
      }
    });
    write(ui('review'),null);
    await refresh();
  } catch (error) {
    report(error);
  } finally {
    review = null;
    working = false;
    controls();
  }
});
ui('grant').addEventListener('click', () => {
  if (!review || review.requested) return;
  const choice = review;
  choice.requested = true;
  controls();
  try {
    // Call the API inside this trusted event, before any await or message.
    const allowed = LiquidAutoPermissions.any(choice.request) ? api.permissions.request(choice.request) : true;
    Promise.resolve(allowed).then(ok => choice.resolve(ok ? 'allow' : 'denied'), () => choice.resolve('denied'));
  } catch {
    choice.resolve('denied');
  }
});
// Site access may also change in the browser's own settings while a review
// is open. Re-read the baseline before attributing any grant to Liquid.
api.permissions.onAdded.addListener(added => {
  if (!review || review.requested) return;
  if (['permissions','origins'].some(group => (added[group] ?? []).some(value => review.request[group].includes(value)))) {
    review.resolve('review_again');
  }
});
ui('cancel').addEventListener('click', () => {
  if (review && !review.requested) review.resolve('cancel');
});
for(const [id,op] of [['disable','disable'],['browser','browser']])ui(id).addEventListener('click',()=>send({op}).then(()=>refresh()).catch(report));
api.storage.onChanged.addListener((_change,area)=>{if(area==='local')refresh().catch(report);});
refresh(true).catch(report);
