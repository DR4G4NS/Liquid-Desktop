'use strict';
globalThis.LiquidPageScan = (() => {
  const budget = Object.freeze({nodes:8192, entries:128, urlBytes:8192, textBytes:49152, milliseconds:200});
  // executeScript serializes this function into the isolated top-frame world.
  // Keep it self-contained. Do not access form values, cookies or link text.
  function inspectDocument(expectedUrl, expires, bounds) {
    const issue = code => ({ok:false,code});
    const encoder = new TextEncoder();
    const started = performance.now();
    const late = () => Date.now()>expires || performance.now()-started>bounds.milliseconds;
    const unsafeUrl = url => {
      if (!['http:','https:'].includes(url.protocol) || url.username || url.password) return true;
      let path;
      try { path = decodeURIComponent(url.pathname); } catch { return true; }
      if (/(?:^|\/)(?:log[-_]?in|sign[-_]?in|auth(?:enticate|orize|entication|orization)?|oauth2?|sso|accounts?|password[-_]?reset)(?:[./_-]|$)/i.test(path)) return true;
      if (/^(?:accounts?|log[-_]?in|sign[-_]?in|auth|sso)\./i.test(url.hostname)) return true;
      // Firefox Xray wrappers do not expose the iterator returned by
      // URLSearchParams.keys() in this isolated world. Inspect bounded keys.
      for (const pair of url.search.slice(1).split('&')) {
        let key;
        try { key=decodeURIComponent(pair.split('=',1)[0].replaceAll('+',' ')); }
        catch { return true; }
        if (/^(?:password|passwd|access_token|id_token|refresh_token|code_verifier|SAMLRequest|SAMLResponse)$/i.test(key)) return true;
      }
      return false;
    };
    if (window.top!==window || location.href!==expectedUrl || unsafeUrl(new URL(location.href))) return issue('scan_private_page');
    if (late()) return issue('scan_timeout');
    const base=document.baseURI;
    if (base.length>bounds.urlBytes) return issue('scan_limits');
    if (unsafeUrl(new URL(base))) return issue('scan_private_page');
    const walker=document.createTreeWalker(document,NodeFilter.SHOW_ELEMENT);
    const links=new Set();
    let nodes=0, skipped=0, duplicates=0, totalBytes=0;
    let node;
    while ((node=walker.nextNode())) {
      if (++nodes>bounds.nodes) return issue('scan_limits');
      if (late()) return issue('scan_timeout');
      if (node.localName==='input') {
        const type=node.getAttribute('type') ?? '';
        const autofill=node.getAttribute('autocomplete') ?? '';
        if (type.length>64 || autofill.length>256 || type.toLowerCase()==='password' ||
          /(?:^|\s)(?:username|current-password|new-password|one-time-code)(?:\s|$)/i.test(autofill)) {
          return issue('scan_private_page');
        }
      }
      if (node.localName==='form') {
        const action=node.getAttribute('action');
        if (action) {
          if (action.length>bounds.urlBytes) return issue('scan_limits');
          try { if (unsafeUrl(new URL(action,base))) return issue('scan_private_page'); }
          catch { return issue('scan_private_page'); }
        }
      }
      if (node.localName!=='a' || node.namespaceURI!=='http://www.w3.org/1999/xhtml') continue;
      const raw=node.getAttribute('href');
      if (!raw) continue;
      if (raw.length>bounds.urlBytes || encoder.encode(raw).length>bounds.urlBytes) return issue('scan_limits');
      if (!raw.trim() || raw.trimStart().startsWith('#') || /[\u0000-\u001f\u007f-\u009f]/u.test(raw)) { skipped++;continue; }
      let url;
      try { url=new URL(raw,base); } catch { skipped++;continue; }
      // Liquid's HTTP intake rejects fragments. Keep them out of selection
      // instead of silently changing the user-provided reference.
      if (unsafeUrl(url) || url.href.includes('#')) { skipped++;continue; }
      if (links.has(url.href)) { duplicates++;continue; }
      const length=encoder.encode(url.href).length;
      totalBytes+=length+(links.size>0 ? 1 : 0);
      if (length>bounds.urlBytes || totalBytes>bounds.textBytes || links.size>=bounds.entries) return issue('scan_limits');
      links.add(url.href);
    }
    if (late()) return issue('scan_timeout');
    return {ok:true,source:location.origin,links:[...links],skipped,duplicates};
  }

  class Scanner {
    constructor(api) { this.api=api; this.running=false; }
    async scan() {
      if (this.running) return {ok:false,code:'busy'};
      this.running=true;
      let timer;
      // A timed-out browser operation retains the single-flight slot until it
      // settles. The script also expires before it reads a delayed document.
      const operation=this.collect(Date.now()+5000).catch(()=>({ok:false,code:'scan_unavailable'}))
        .finally(()=>{this.running=false;});
      try {
        return await Promise.race([operation,new Promise(resolve=>{
          timer=setTimeout(()=>resolve({ok:false,code:'scan_timeout'}),5000);
        })]);
      } finally { clearTimeout(timer); }
    }
    async collect(expires) {
      const [tab]=await this.api.tabs.query({active:true,lastFocusedWindow:true});
      if (!Number.isSafeInteger(tab?.id) || tab.id<0 || tab.incognito || typeof tab.url!=='string'
        || tab.url.length>budget.urlBytes || !/^https?:\/\//i.test(tab.url) || Date.now()>expires) return {ok:false,code:'scan_unavailable'};
      const [top]=await this.api.scripting.executeScript({target:{tabId:tab.id,frameIds:[0]},
        func:inspectDocument,args:[tab.url,expires,budget]});
      const r=top?.result;
      if (top?.frameId!==0 || !r) return {ok:false,code:'scan_unavailable'};
      if (!r.ok) return {ok:false,code:['scan_private_page','scan_limits','scan_timeout'].includes(r.code)?r.code:'scan_unavailable'};
      if (r.source!==new URL(tab.url).origin || !Array.isArray(r.links) || r.links.length>budget.entries ||
        ![r.skipped,r.duplicates].every(v=>Number.isSafeInteger(v)&&v>=0&&v<=budget.nodes) ||
        !r.links.every(v=>typeof v==='string'&&v.length<=budget.urlBytes&&!/[\r\n]/.test(v))) return {ok:false,code:'scan_unavailable'};
      if (r.links.length) LiquidCapture.validateText(r.links.join('\n'));
      return {ok:true,links:r.links,source:r.source,skipped:r.skipped,duplicates:r.duplicates};
    }
  }
  return {budget,inspectDocument,Scanner};
})();
