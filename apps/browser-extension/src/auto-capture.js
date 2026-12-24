'use strict';
// Persist the browser-side transition before each operation that has effects in the other application.
globalThis.LiquidAutoCapture = (() => {
  const key = 'liquidAutomaticTicket', historyKey = 'liquidAutomaticHistory';
  const sleep = ms => new Promise(resolve => setTimeout(resolve,ms));
  const phases = ['prepared','starting','active','releasing','released','absent'];
  const jobStates = ['held','queued','transferring','pausing','paused','interrupted','finalizing',
    'completed','failed','cancelling','cancelled'];
  function validTicket(row) {
    try {
      return ['offering','pausing','resume_browser','release_only','starting','active','uncertain','releasing','verified','finishing'].includes(row.step) &&
        ['binding_id','capture_id','browser_instance'].every(k=>LiquidCapture.isUuid(row[k])) &&
        (row.job_id===undefined || LiquidCapture.isUuid(row.job_id)) && Number.isSafeInteger(row.download_id) && row.download_id>=0 &&
        typeof row.startTime==='string' && Number.isFinite(Date.parse(row.startTime)) &&
        Number.isSafeInteger(row.size) && row.size>0 && /^[a-f0-9]{64}$/.test(row.sha256) &&
        LiquidAutoPolicy.eligibleUrl(row.url,LiquidAutoPolicy.rule(new URL(row.url).origin)) &&
        row.filename===LiquidAutoPolicy.filenameOf(row.url);
    } catch {return false;}
  }
  function confirmed(row, job) {
    return job?.state === 'completed' && job.verification === 'matched' && job.expected_sha256 === row.sha256 &&
      job.local_sha256 === row.sha256 && job.received === row.size && job.total === row.size;
  }
  function sameItem(row, item) {
    return item && item.incognito === false && item.id === row.download_id && item.url === row.url &&
      (!item.finalUrl || item.finalUrl === row.url) && LiquidAutoPolicy.browserTime(item.startTime) === row.startTime;
  }
  function paused(item) {
    return item?.paused === true && item.canResume === true && ['in_progress','interrupted'].includes(item.state);
  }
  function cancelledOriginal(item) {
    if (item?.state !== 'interrupted' || item.canResume !== false) return false;
    // Chromium retains IsPaused() after Cancel() but identifies the terminal
    // reason as USER_CANCELED. Firefox also exposes non-resumable interruption.
    return item.error === 'USER_CANCELED' ||
      (item.error === undefined && !item.paused);
  }
  class Native {
    constructor(connect, uuid) { this.connect=connect; this.uuid=uuid; this.session=null; }
    close() { this.session?.close(); this.session=null; }
    async send(op, row) {
      const session = this.session ??= this.connect(), request_id = this.uuid();
      try {
        const request = {op,v:2,request_id};
        if (op !== 'hello') Object.assign(request, {binding_id:row.binding_id, capture_id:row.capture_id,
          browser_instance:row.browser_instance, download_id:row.download_id});
        if (op === 'offer') Object.assign(request, {url:row.url,filename:row.filename,sha256:row.sha256,size:row.size});
        if (op === 'start') request.browser_paused = true;
        const reply = await session.exchange(request);
        if (reply?.v !== 2 || reply.request_id !== request_id) throw new Error('invalid_response');
        if (reply.result === 'error') throw new Error('host_unavailable');
        if (op === 'hello') {
          if (!LiquidCapture.keysAre(reply,['v','request_id','result','binding_id','automatic_takeover']) ||
              reply.result !== 'hello' || reply.automatic_takeover !== true || !LiquidCapture.isUuid(reply.binding_id))
            throw new Error('unsupported_version');
          return reply;
        }
        if (!LiquidCapture.keysAre(reply,['v','request_id','result','binding_id','capture_id','browser_instance','download_id','phase','job']) ||
            reply.result !== 'takeover' || !phases.includes(reply.phase) ||
            ['binding_id','capture_id','browser_instance','download_id'].some(k => reply[k] !== request[k]) ||
            (reply.job !== null && (!LiquidCapture.isUuid(reply.job?.id) || !jobStates.includes(reply.job.state))))
          throw new Error('invalid_response');
        return reply;
      } catch(error) { this.close(); throw error; }
    }
  }
  class Transfers {
    constructor({storage, downloads, native, proof, uuid, allowed, wait = sleep}) {
      Object.assign(this,{storage, downloads, native, proof, uuid, allowed, wait});
      this.busy=false;
    }
    async read() {
      const row=(await this.storage.get(key))[key];
      if (row===undefined) return null;
      if (!validTicket(row)) throw new Error('storage_invalid');
      return row;
    }
    async save(row, step) {
      row.step=step;
      const persisted={...row};
      // Only the first anonymous probe needs the ETag. A restarted offer is
      // reconciled with the daemon; it never replays a probe from storage.
      delete persisted.etag;
      await this.storage.set({[key]:persisted});
    }
    async item(row) {
      const [item] = await this.downloads().search({id:row.download_id});
      return sameItem(row,item) ? item : null;
    }
    async finish(row, result) {
      // Receipts contain opaque IDs and disposition only. Remove URL and proof after reconciliation.
      const old = (await this.storage.get(historyKey))[historyKey] ?? [];
      const receipt = {capture_id:row.capture_id, result, job_id:row.job_id ?? null};
      await this.storage.set({[historyKey]:[receipt,...old.filter(r=>r.capture_id !== row.capture_id)].slice(0,8)});
      await this.storage.remove(key);
      this.native.close?.();
    }
    async finishVerified(row) {
      await this.save(row,'finishing');
      const ack=await this.native.send('finish',row);
      if (['absent','released'].includes(ack.phase)) await this.finish(row,'liquid');
    }
    async take(proof, instance) {
      if (this.busy) return false;
      this.busy=true;
      let row;
      try {
        if (await this.read() || !await this.allowed(proof.url)) return false;
        let hello;
        try { hello=await this.native.send('hello'); }
        catch {
          await this.finish({capture_id:this.uuid()},'host_unavailable');
          return false;
        }
        row={...proof,browser_instance:instance,binding_id:hello.binding_id,capture_id:this.uuid()};
        await this.save(row,'offering');
        const offer = await this.native.send('offer',row);
        if (offer.phase !== 'prepared' || offer.job || !await this.proof(row)) {
          await this.abandon(row); return false;
        }
        // Firefox can only resume an interrupted download after some bytes have reached its partial.
        let item;
        for (let k=0;k<12;k++) {
          item=await this.item(row);
          if (!item || item.state !== 'in_progress' || item.paused || item.bytesReceived>0) break;
          await this.wait(100);
        }
        if (!item || item.state !== 'in_progress' || item.paused || !(item.bytesReceived>0) || !await this.allowed(row.url)) {
          await this.abandon(row); return false;
        }
        await this.save(row,'pausing');
        await this.downloads().pause(row.download_id);
        if (!paused(await this.item(row)) || !await this.allowed(row.url)) {
          await this.abandon(row); return false;
        }
        await this.save(row,'starting');
        const start = await this.native.send('start',row);
        await this.resolve(row,start);
        return true;
      } catch {
        if (row) await this.failure(row);
        return false;
      } finally { this.busy=false; }
    }
    async resume(row) {
      const item=await this.item(row);
      if (!item || item.state === 'complete' || cancelledOriginal(item)) return true;
      if (paused(item)) {
        await this.downloads().resume(row.download_id);
        return !paused(await this.item(row));
      }
      return !item.paused;
    }
    async abandon(row) {
      // No start operation has been issued in these phases. Restore any pause first even if Liquid is offline.
      const wasPausing=row.step === 'pausing' || row.step === 'resume_browser';
      if (wasPausing) {
        await this.save(row,'resume_browser');
        if (!await this.resume(row)) return;
      }
      await this.save(row,'release_only');
      const release = await this.native.send('release',row);
      if (['absent','released'].includes(release.phase)) await this.finish(row,'browser');
    }
    async failure(row) {
      try {
        if (['finishing','verified'].includes(row.step)) return;
        if (['starting','active','uncertain','releasing'].includes(row.step)) await this.save(row,'uncertain');
        else await this.abandon(row);
      } catch { /* Durable ticket remains for the alarm/startup and the settings page. */ }
    }
    async resolve(row, reply) {
      const item=await this.item(row);
      if (reply.job && !row.job_id) { row.job_id=reply.job.id; await this.save(row,row.step); }
      if (row.job_id && reply.job && row.job_id!==reply.job.id) throw new Error('invalid_response');
      if (reply.phase === 'prepared' || ['absent','released'].includes(reply.phase)) {
        await this.save(row,'resume_browser');
        await this.abandon(row); return;
      }
      if (row.step === 'verified' && confirmed(row,reply.job) && (!item || cancelledOriginal(item))) {
        await this.finishVerified(row); return;
      }
      if (confirmed(row,reply.job) && paused(item) && await this.allowed(row.url) && row.step !== 'releasing') {
        await this.save(row,'verified');
        // Re-read at the last reversible point. Never cancel a completed or user-resumed browser download.
        if (paused(await this.item(row)) && await this.allowed(row.url)) {
          await this.downloads().cancel(row.download_id);
          const after=await this.item(row);
          if (!after || cancelledOriginal(after)) await this.finishVerified(row);
          // A successful call can precede the terminal onChanged event. Keep the
          // verified receipt while the browser publishes its cancellation.
          return;
        }
      }
      if (row.step === 'releasing' || !paused(item) || !await this.allowed(row.url) ||
          ['completed','failed','cancelled','paused','interrupted'].includes(reply.job?.state)) {
        await this.release(row); return;
      }
      if (row.step!=='active') await this.save(row,'active');
    }
    async release(row) {
      await this.save(row,'releasing');
      const result=await this.native.send('release',row);
      if (result.job && row.job_id && row.job_id !== result.job.id) throw new Error('invalid_response');
      if (confirmed(row,result.job) && cancelledOriginal(await this.item(row))) {
        await this.finishVerified(row); return;
      }
      if (['absent','released'].includes(result.phase) || ['completed','failed','cancelled'].includes(result.job?.state)) {
        if (await this.resume(row)) await this.finish(row,result.job?.state === 'completed' ? 'review_both' : 'browser');
      }
    }
    async recover(forceBrowser=false) {
      if (this.busy) return;
      this.busy=true;
      try {
        const row=await this.read();
        if (!row) return;
        if (row.step === 'finishing') {await this.finishVerified(row); return;}
        if (['offering','pausing','resume_browser','release_only'].includes(row.step)) { await this.abandon(row); return; }
        if (forceBrowser || row.step === 'releasing' || !await this.allowed(row.url)) {
          await this.release(row); return;
        }
        // After a crash query the outcome. Status never authorizes a fresh start.
        await this.resolve(row,await this.native.send('status',row));
      } finally { this.busy=false; }
    }
  }
  return {Transfers,Native,key,historyKey,confirmed,paused};
})();
