'use strict';
(() => {
  const api=globalThis.browser ?? globalThis.chrome;
  const configKey='liquidAutomaticRule', instanceKey='liquidBrowserInstance', alarm='liquidAutomaticReconcile';
  const P=LiquidAutoPolicy, T=LiquidAutoCapture;
  let policy=null, listeners=[], timer, registration=0, failures=0;
  const chromiumWorker=!!api.runtime.getManifest().background?.service_worker;
  let networkScope=null, deliver=null, startup=null;
  const allowed=async url=>policy && P.eligibleUrl(url,policy) && await api.permissions.contains(P.permission(policy));
  const transfers=new T.Transfers({storage:api.storage.local,downloads:()=>api.downloads,
    native:new T.Native(()=>openLiquidPort(api.runtime,5500),()=>crypto.randomUUID()),proof:P.canReproduce,
    uuid:()=>crypto.randomUUID(),allowed});
  function watch(event,handler,...filter) {
    event.addListener(handler,...filter);
    listeners.push(()=>event.removeListener(handler));
  }
  async function recover(force=false) {
    try { await transfers.recover(force); failures=0; }
    catch(error) { failures=Math.min(failures+1,6); throw error; }
    finally { await schedule(); }
  }
  async function schedule() {
    clearTimeout(timer);
    const row=await transfers.read();
    if (row) {
      const delay=failures ? Math.min(60000,1000*2**failures) : ['active','starting','verified'].includes(row.step) ? 800 : 5000;
      timer=setTimeout(()=>recover().catch(()=>{}),delay);
      if (api.alarms && !await api.alarms.get(alarm)) await api.alarms.create(alarm,{periodInMinutes:1});
    } else if (api.alarms) await api.alarms.clear(alarm);
  }
  function publicContext(details) {
    // Chromium omits incognito on webRequest events. Its manifest forbids running
    // in private contexts. The DownloadItem itself must still explicitly be non-private.
    return details.incognito===undefined && api.extension.inIncognitoContext===false ? {...details,incognito:false} : details;
  }
  function route(kind,details) {
    if (deliver) deliver(kind,details,false);
    else startup?.push(kind,details);
  }
  function detachNetwork() {
    for (const remove of listeners.splice(0)) remove();
    networkScope=null;
  }
  function listen(urls) {
    const scope=urls.join(' ');
    if(networkScope===scope) return;
    detachNetwork();
    watch(api.webRequest.onBeforeRequest,d=>route('before',publicContext(d)),{urls});
    watch(api.webRequest.onBeforeRedirect,d=>route('redirect',publicContext(d)),{urls});
    watch(api.webRequest.onHeadersReceived,d=>route('headers',publicContext(d)),{urls},['responseHeaders']);
    watch(api.downloads.onCreated,item=>route('created',item));
    watch(api.downloads.onChanged,delta=>{
      if (!delta.paused && !delta.state) return;
      transfers.read().then(row=>{
        if (row?.download_id===delta.id && !transfers.busy) recover().catch(()=>{});
      }).catch(()=>{});
    });
    networkScope=scope;
  }
  const webUrls=['http://*/*','https://*/*'];
  async function attach() {
    const version=++registration;
    policy=null;deliver=null;
    const data=await api.storage.local.get([configKey,instanceKey]);
    let next;
    if (data[configKey]) {
      next=P.rule(data[configKey].origin,data[configKey].excluded);
      if (!await api.permissions.contains(P.permission(next))) next=null;
    }
    if (version!==registration) return;
    const waiting=startup;startup=null;
    policy=next;
    if (policy && LiquidCapture.isUuid(data[instanceKey])) {
      const observers=new P.Observations();
      const pending=new P.PendingDownloads(observers,proof=>{
        transfers.take(proof,data[instanceKey]).catch(()=>{}).finally(()=>schedule().catch(()=>{}));
      });
      deliver=(kind,d,compact)=>{
        if (!P.eligibleUrl(d.url,policy)) return;
        if (kind==='before') observers.before(d,policy);
        else if(kind==='redirect') observers.redirect(d);
        else if(kind==='created') pending.created(d,policy);
        else if(compact) pending.proven(d,d.proof,policy);
        else pending.headers(d,policy);
      };
      listen(chromiumWorker ? webUrls : P.permission(policy).origins);
      if(waiting && !waiting.replay(deliver)) observers.overflowUntil=Date.now()+10000;
    } else detachNetwork();
    await schedule();
  }
  const rules = new LiquidAutoPermissions.Rules({
    storage:api.storage.local, permissions:api.permissions, transfers, configKey, instanceKey, attach, recover
  });
  let cleanup, cleanupRequested = false;
  function afterReview() {
    // If the options tab disappears while the browser prompt is open, the
    // browser releases its lock. On MV3 restart, resume this same cleanup.
    if (!navigator.locks) return;
    cleanupRequested = true;
    if (cleanup) return;
    cleanup = navigator.locks.request(LiquidAutoPermissions.lock, async () => {
      cleanupRequested = false;
      if (await rules.run(() => rules.reconcile())) setTimeout(afterReview, 1000);
    }).catch(() => {}).finally(() => {
      cleanup = null;
      if (cleanupRequested) afterReview();
    });
  }
  async function settings(message) {
    const data=await api.storage.local.get([configKey,instanceKey,T.key,T.historyKey]);
    if (message.op==='get' && LiquidCapture.keysAre(message,['op'])) {
      // Only public receipt fields reach settings. Keep stale URLs, paths and
      // unrecognized values from an older or damaged ticket out of the view.
      const id=value=>LiquidCapture.isUuid(value) ? value : null;
      const ticket=data[T.key];
      const stages=['offering','pausing','resume_browser','release_only','starting','active','releasing','verified','finishing'];
      const active=ticket ? (stages.includes(ticket.step) ? ticket.step : 'pending') : null;
      const results=['liquid','browser','review_both','host_unavailable'];
      const history=Array.isArray(data[T.historyKey]) ? data[T.historyKey].slice(0,8)
        .filter(row=>id(row?.capture_id) && results.includes(row.result))
        .map(row=>({capture_id:row.capture_id,job_id:id(row.job_id),result:row.result})) : [];
      return {config:data[configKey]??null, enabled:!!policy, active,
        captureId:id(ticket?.capture_id),bindingId:id(ticket?.binding_id),jobId:id(ticket?.job_id),
        history,busy:transfers.busy};
    }
    if (message.op==='browser' && LiquidCapture.keysAre(message,['op'])) {
      if (transfers.busy) throw new Error('busy');
      await recover(true); return {};
    }
    if (message.op === 'prepare' && LiquidCapture.keysAre(message,['op','id','origin','excluded']) && LiquidCapture.isUuid(message.id)) {
      const target = P.rule(message.origin, message.excluded);
      const result = await rules.run(() => rules.prepare(message.id, target));
      afterReview();
      return result;
    }
    if (message.op === 'commit' && LiquidCapture.keysAre(message,['op','id']) && LiquidCapture.isUuid(message.id)) {
      await rules.run(() => rules.complete(message.id));
      return {};
    }
    if (message.op === 'cancel' && LiquidCapture.keysAre(message,['op','id','requested']) &&
        LiquidCapture.isUuid(message.id) && typeof message.requested === 'boolean') {
      await rules.run(() => rules.cancel(message.id, message.requested));
      return {};
    }
    if (message.op === 'disable' && LiquidCapture.keysAre(message,['op'])) {
      if (!navigator.locks) {await rules.run(() => rules.disable()); return {};}
      await navigator.locks.request(LiquidAutoPermissions.lock, {ifAvailable:true}, async locked => {
        if (!locked) throw new Error('busy');
        await rules.run(() => rules.disable());
      });
      return {};
    }
    throw new Error('invalid_rule');
  }
  api.permissions.onAdded.addListener(afterReview);
  api.storage.onChanged.addListener((changes, area) => {
    if (area === 'local' && (changes[T.historyKey] || changes[T.key] && !changes[T.key].newValue)) afterReview();
  });
  afterReview();
  api.permissions.onAdded.addListener(()=>attach().catch(()=>{}));
  api.permissions.onRemoved.addListener(()=>{attach().then(()=>recover()).catch(()=>{});});
  api.runtime.onStartup.addListener(()=>attach().then(()=>recover()).catch(()=>{}));
  api.runtime.onMessage.addListener((msg,sender,reply)=>{
    if (sender.id!==api.runtime.id || sender.url!==api.runtime.getURL('auto.html') || sender.tab?.incognito) return false;
    settings(msg).then(data=>reply({ok:true,...data}),error=>reply({ok:false,code:error.message}));
    return true;
  });
  api.alarms?.onAlarm.addListener(a=>{if(a.name===alarm) recover().catch(()=>{});});
  // Register synchronously on worker startup. Chromium still enforces its host
  // grants on this filter. A fresh or revoked profile lacks the downloads API.
  if(chromiumWorker && api.downloads?.onCreated && api.webRequest?.onBeforeRequest) {
    startup=new P.StartupEvents();
    listen(webUrls);
  }
  attach().then(()=>recover()).catch(()=>{});
})();
