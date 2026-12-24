'use strict';
// Evidence for a public, independently reproducible representation. Nothing here cancels a download.
globalThis.LiquidAutoPolicy = (() => {
  const maxUrl = 2048, lifetime = 10000, maxRequests = 64;
  const api = globalThis.browser ?? globalThis.chrome;
  const required = api?.runtime.getManifest().permissions ?? [];
  const optional = required.includes('webRequest') ? ['downloads'] : ['downloads', 'webRequest'];
  function rule(origin, excluded = []) {
    if (typeof origin !== 'string' || origin.length > maxUrl || !Array.isArray(excluded) || excluded.length > 16)
      throw new Error('invalid_rule');
    const url = new URL(origin);
    if (!['http:', 'https:'].includes(url.protocol) || url.username || url.password ||
        url.search || url.hash || url.pathname !== '/' || /[\\\s]/u.test(origin)) throw new Error('invalid_rule');
    if (!excluded.every(path => typeof path === 'string' && path.startsWith('/') && path.length <= 256 &&
        !/[?#\\\s]/u.test(path))) throw new Error('invalid_rule');
    return {origin: url.origin, excluded: [...new Set(excluded)]};
  }
  // Browsers grant host permissions across ports. The runtime rule also checks the exact port.
  const permission = policy => ({permissions: optional, origins: [new URL(policy.origin).protocol + '//' + new URL(policy.origin).hostname + '/*']});
  function eligibleUrl(raw, policy) {
    if (!policy || typeof raw !== 'string' || raw.length > maxUrl || /[?#\\\s]/u.test(raw)) return false;
    try {
      const url = new URL(raw);
      const path = decodeURIComponent(url.pathname);
      return ['http:','https:'].includes(url.protocol) && !url.username && !url.password && url.origin === policy.origin && !/[\\\u0000-\u001f\u007f]/u.test(path) &&
        !/(?:^|\/)(?:account|accounts|auth|login|logout|signin|oauth|private)(?:\/|$)/i.test(path) &&
        !policy.excluded.some(prefix => url.pathname.startsWith(prefix) || path.startsWith(prefix));
    } catch { return false; }
  }
  function filenameOf(url) {
    let name;
    try { name=decodeURIComponent(new URL(url).pathname.split('/').at(-1)); } catch { return null; }
    if (!name || new TextEncoder().encode(name).length>240 || name.startsWith('.') || /[ .]$/.test(name) ||
        /[\\/:<>|"?*\u0000-\u001f\u007f-\u009f\u202a-\u202e\u2066-\u2069]/u.test(name) ||
        /^(?:CON|AUX|PRN|NUL|CONIN\$|CONOUT\$|(?:COM|LPT)[0-9¹²³])(?:\.|$)/i.test(name)) return null;
    return name;
  }
  function headersOf(headers) {
    const names = ['content-length','content-disposition','content-encoding','content-digest','repr-digest','etag','cache-control','vary'];
    const values = new Map();
    for (const header of headers ?? []) {
      const key = header.name.toLowerCase();
      if (!names.includes(key)) continue;
      if (values.has(key) || typeof header.value !== 'string' || header.value.length > 2048) return null;
      values.set(key, header.value.trim());
    }
    return values;
  }
  function digest(value) {
    // RFC 9530 + RFC 8941 byte sequence. Reject duplicate sha-256 entries and malformed encodings.
    const entries = (value ?? '').split(',').map(s => s.trim()).filter(s => /^sha-256\s*=/i.test(s));
    if (entries.length !== 1) return null;
    const match = /^sha-256=:([A-Za-z0-9+/]{43}=):$/.exec(entries[0]);
    if (!match) return null;
    const bytes = atob(match[1]);
    if (bytes.length !== 32 || btoa(bytes) !== match[1]) return null;
    return Array.from(bytes, c => c.charCodeAt(0).toString(16).padStart(2,'0')).join('');
  }
  function evidence(details) {
    if (details.incognito !== false || details.method !== 'GET' || details.statusCode !== 200 || details.fromCache ||
        !Number.isInteger(details.tabId) || details.tabId < 0) return null;
    const h = headersOf(details.responseHeaders);
    if (!h || !/^attachment(?:;|$)/i.test(h.get('content-disposition') ?? '') ||
        (h.has('content-encoding') && h.get('content-encoding').toLowerCase() !== 'identity') ||
        /\b(?:private|no-store)\b/i.test(h.get('cache-control') ?? '') ||
        /(?:\*|\bcookie\b|\bauthorization\b)/i.test(h.get('vary') ?? '')) return null;
    const repr = digest(h.get('repr-digest')), body = digest(h.get('content-digest'));
    if ((!repr && !body) || (h.has('repr-digest') && !repr) || (h.has('content-digest') && !body) ||
        (repr && body && repr !== body)) return null;
    const length = h.get('content-length') ?? '', etag = h.get('etag') ?? '';
    if (!/^[1-9]\d{0,15}$/.test(length) || !Number.isSafeInteger(Number(length)) ||
        !/^"[!#-~]{1,192}"$/.test(etag)) return null;
    return {url: details.url, size: Number(length), etag, sha256: repr ?? body};
  }
  const browserTime=value=>value instanceof Date ? value.toISOString() : value;
  // A download event has no request ID. Require one unambiguous, recent request observed from
  // its beginning. A concurrent request, redirect or missing event sends the file down the browser path.
  class Observations {
    constructor(now = Date.now) { this.now = now; this.requests = new Map(); this.overflowUntil = 0; }
    before(d, policy) {
      this.prune();
      if (!eligibleUrl(d.url, policy) || d.incognito !== false) return;
      if (this.requests.has(d.requestId)) { this.requests.get(d.requestId).invalid = true; return; }
      if (this.requests.size >= maxRequests) { this.overflowUntil = this.now() + lifetime; return; }
      let sourceOrigin;
      try { sourceOrigin=new URL(d.originUrl || d.documentUrl || d.initiator).origin; } catch { /* Unknown initiator. */ }
      const invalid=d.method!=='GET' || d.tabId<0 || !['main_frame','sub_frame'].includes(d.type) || sourceOrigin!==policy.origin;
      this.requests.set(d.requestId,{url:d.url,at:this.now(),invalid,tab:d.tabId,sourceOrigin});
    }
    response(d) { this.recordProof(d,evidence(d)); }
    recordProof(d,proof) {
      const item = this.requests.get(d.requestId);
      if (item && !item.invalid && item.url === d.url && item.tab === d.tabId) item.proof = proof;
    }
    redirect(d) {
      const item = this.requests.get(d.requestId);
      if (item) item.invalid = true;
    }
    prune() {
      for (const [id,item] of this.requests) if (this.now() - item.at > lifetime) this.requests.delete(id);
    }
    match(download, policy) {
      this.prune();
      if (this.now() < this.overflowUntil || !download || !eligibleUrl(download.url, policy) ||
          !Number.isSafeInteger(download.id) || download.id < 0 || download.incognito !== false ||
          download.paused || download.state !== 'in_progress' || !['safe',undefined].includes(download.danger) ||
          download.byExtensionId || (download.finalUrl && download.finalUrl !== download.url)) return null;
      const related = Array.from(this.requests.values()).filter(item => item.url === download.url);
      if (related.length !== 1) return null;
      const item = related[0], proof = item.proof, timestamp=browserTime(download.startTime), started = Date.parse(timestamp);
      try { if (new URL(download.referrer).origin!==item.sourceOrigin) return null; } catch { return null; }
      if (!proof || item.invalid || !Number.isFinite(started) || Math.abs(started - item.at) > lifetime ||
          (download.totalBytes > 0 && download.totalBytes !== proof.size)) return null;
      item.invalid = true;
      const filename=filenameOf(download.url);
      if (!filename) return null;
      return {...proof, filename, download_id:download.id, startTime:timestamp};
    }
  }
  class PendingDownloads {
    constructor(observations, deliver, now=Date.now) {
      this.observations=observations;
      this.deliver=deliver;
      this.now=now;
      this.pending=new Map();
    }
    created(item, policy) {
      this.prune();
      if (!item || item.incognito!==false || !eligibleUrl(item.url,policy) || this.pending.size>=8) return;
      const previous=this.pending.get(item.url);
      if (previous) {previous.ambiguous=true;return;}
      // Hold only the fields needed to match a download. The API's object can also
      // contain an absolute path or a referrer with private query parameters.
      const candidate={};
      for (const key of ['id','incognito','url','startTime','state','paused','danger','byExtensionId','finalUrl','totalBytes'])
        candidate[key]=item[key];
      try { candidate.referrer=new URL(item.referrer).origin; } catch { return; }
      const entry={item:candidate,at:this.now()};
      this.pending.set(item.url,entry);
      const url=item.url;
      const expiry=setTimeout(()=>{if(this.pending.get(url)===entry)this.pending.delete(url);},2000);
      expiry.unref?.();
      this.tryMatch(item.url,policy);
    }
    headers(details,policy) {
      this.proven(details,evidence(details),policy);
    }
    proven(details,proof,policy) {
      this.observations.recordProof(details,proof);
      this.tryMatch(details.url,policy);
    }
    prune() {
      for(const [url,record] of this.pending) if(this.now()-record.at>2000)this.pending.delete(url);
    }
    tryMatch(url,policy) {
      this.prune();
      const candidate=this.pending.get(url);
      if (!candidate || candidate.ambiguous) return;
      const proof=this.observations.match(candidate.item,policy);
      if (proof) {this.pending.delete(url);this.deliver(proof);}
    }
  }
  // A Chromium worker may receive its first navigation before storage returns the
  // saved rule. Keep only public correlation fields; discarded events are never
  // written to storage or forwarded to the native host.
  function startupEvent(kind,d) {
    if (d.incognito!==false || typeof d.url!=='string' || d.url.length>maxUrl) return null;
    let origin;
    try { origin=new URL(d.url).origin; } catch { return null; }
    if (!eligibleUrl(d.url,{origin,excluded:[]})) return null;
    const requestId=d.requestId;
    if(kind!=='created' && (typeof requestId!=='string' || requestId.length>128)) return null;
    const record={url:d.url,tabId:d.tabId,requestId,incognito:false};
    if(kind==='redirect') return record;
    if(kind==='headers') return {...record,proof:evidence(d)};
    if(kind==='before') {
      let initiator;
      try { initiator=new URL(d.originUrl || d.documentUrl || d.initiator).origin; } catch { /* Empty or opaque origin. */ }
      const type=['main_frame','sub_frame'].includes(d.type) ? d.type : 'other';
      return {...record,method:d.method==='GET'?'GET':'other',type,initiator:initiator===origin?origin:undefined};
    }
    if(kind!=='created' || d.byExtensionId || (d.finalUrl && d.finalUrl!==d.url)) return null;
    let referrer;
    try { referrer=new URL(d.referrer).origin; } catch { return null; }
    if (referrer!==origin) return null;
    return {url:d.url,id:d.id,incognito:false,startTime:browserTime(d.startTime),referrer,
      danger:d.danger,state:d.state,paused:d.paused,totalBytes:d.totalBytes};
  }
  class StartupEvents {
    constructor(now=Date.now) { this.now=now;this.deadline=now()+3000;this.items=[];this.overflow=false; }
    push(kind,details) {
      if (this.overflow || this.now()>this.deadline) return;
      const event=startupEvent(kind,details);
      if (!event) return;
      if (this.items.length>=32) {this.items=[];this.overflow=true;return;}
      this.items.push([kind,event]);
    }
    replay(deliver) {
      if(this.overflow || this.now()>this.deadline) return false;
      for(const [kind,details] of this.items) deliver(kind,details,true);
      return true;
    }
  }
  async function canReproduce(proof, fetcher = fetch) {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), 3500);
    try {
      const response = await fetcher(proof.url, {method:'GET', credentials:'omit', redirect:'error',
        cache:'no-store', referrerPolicy:'no-referrer', headers:{Range:'bytes=0-0','If-Range':proof.etag}, signal:controller.signal});
      if (response.status !== 206 || response.url !== proof.url || response.headers.get('etag') !== proof.etag ||
          response.headers.get('content-range') !== 'bytes 0-0/' + proof.size || response.headers.get('content-length') !== '1' ||
          ![null,'identity'].includes(response.headers.get('content-encoding'))) return false;
      const reader = response.body?.getReader();
      if (!reader) return false;
      let n = 0;
      for (;;) {
        const {value,done} = await reader.read();
        if (done) return n === 1;
        n += value.byteLength;
        if (n > 1) return false;
      }
    } catch { return false; }
    finally { clearTimeout(timer); controller.abort(); }
  }
  return {rule, permission, optional, eligibleUrl, filenameOf, browserTime, StartupEvents, PendingDownloads, evidence, digest, Observations, canReproduce};
})();
