'use strict';
/* The browser remains responsible for the original tab/download. A menu click
   opens a text review. The ordinary Prepare button performs durable capture. */
globalThis.LiquidContext = (() => {
  const menuId = 'liquid-review-link';
  const maxCandidates = 8;
  const lifetimeMs = 120000;
  class Candidates {
    constructor({uuid, now = Date.now}) {
      this.uuid=uuid;
      this.now=now;
      this.items=new Map();
    }
    add(text) {
      LiquidCapture.validateText(text);
      if (typeof text !== 'string' || text.includes('\n') || text.includes('\r')) {
        throw new LiquidCapture.CaptureError('invalid_text');
      }
      if (this.items.size >= maxCandidates) throw new LiquidCapture.CaptureError('candidate_capacity');
      const id=this.uuid();
      const timer=setTimeout(()=>this.remove(id),lifetimeMs);
      this.items.set(id,{text,expires:this.now()+lifetimeMs,timer});
      return id;
    }
    remove(id) {
      const item=this.items.get(id);
      if (item) { clearTimeout(item.timer);this.items.delete(id); }
      return item;
    }
    take(id) {
      const item=this.remove(id);
      if (!item || item.expires<=this.now()) throw new LiquidCapture.CaptureError('candidate_expired');
      return item.text;
    }
  }
  function route(value,popup) {
    if (value === popup) return {kind:'popup'};
    const url=typeof value === 'string' && value.startsWith(popup+'#') ? value.slice(popup.length+1) : '';
    if (url.startsWith('candidate=') && LiquidCapture.isUuid(url.slice(10))) return {kind:'candidate',id:url.slice(10)};
    if (url.startsWith('issue=') && ['candidate_capacity','invalid_text','unsupported_source'].includes(url.slice(6))) {
      return {kind:'issue',code:url.slice(6)};
    }
    return null;
  }
  async function clicked(api,candidates,info,tab) {
    if (info.menuItemId !== menuId || !tab || tab.incognito) return;
    const popup=api.runtime.getURL('popup.html');
    let id,url;
    try {
      id=candidates.add(info.linkUrl);
      url=popup+'#candidate='+id;
    } catch (error) {
      url=popup+'#issue='+(error instanceof LiquidCapture.CaptureError ? error.code : 'invalid_text');
    }
    try {
      await api.tabs.create({url});
    } catch {
      if (id) candidates.remove(id);
      // Keep only a public error code. The user sees it on the normal toolbar
      // panel even if the worker restarts after failing to open the review.
      await api.storage.session.set({liquidMenuIssue:'candidate_tab_failed'});
      await api.action.setBadgeText({text:'!'});
    }
  }
  return {Candidates,menuId,maxCandidates,lifetimeMs,clicked,route};
})();
