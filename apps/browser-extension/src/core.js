'use strict';
// Shared by the event page, Chromium worker and dependency-free Node tests.
globalThis.LiquidCapture = (() => {
  const limits = Object.freeze({frame_bytes: 65536, text_bytes: 49152, line_bytes: 8192, entries: 128});
  // The daemon IPC version can change independently of the v1 browser contract.
  // Check each reviewed host explicitly, along with its exact capabilities and limits.
  const reviewedIpc = [24,25,28,29,30];
  const capabilities = Object.freeze({prepare_links: true, automatic_takeover: false,
    transfer_start: false, session_transfer: false, private_context: false});
  const storageKey = 'liquid.capture.v1';
  const maxRecords = 32;
  const maxStorage = 2 * 1024 * 1024;
  const terminalCodes = ['batch_removed', 'idempotency_conflict'];
  const hostCodes = ['invalid_request', 'unsupported_version', 'unsupported_source',
    'binding_mismatch', 'daemon_unavailable', 'ipc_failed', 'outcome_unknown',
    'daemon_rejected', 'capacity_exceeded', ...terminalCodes];
  class CaptureError extends Error {
    constructor(code) { super(code); this.code = code; }
  }
  function requireValue(condition, code) {
    if (!condition) throw new CaptureError(code);
  }
  const keysAre = (value, names) => !!value && typeof value === 'object' && !Array.isArray(value)
    && Object.keys(value).length === names.length && names.every(key => Object.hasOwn(value, key));
  const bytes = value => new TextEncoder().encode(value).length;
  const isUuid = value => typeof value === 'string'
    && /^[a-f0-9]{8}(-[a-f0-9]{4}){3}-[a-f0-9]{12}$/.test(value)
    && value !== '00000000-0000-0000-0000-000000000000';
  const terminal = code => terminalCodes.includes(code);
  function validateText(text) {
    requireValue(typeof text === 'string' && text.length <= limits.text_bytes && bytes(text) <= limits.text_bytes
      && !/[\u0000-\u0009\u000b-\u000c\u000e-\u001f\u007f-\u009f\ud800-\udfff]/u.test(text), 'invalid_text');
    const lines = text.split(/\r?\n/);
    let count = 0;
    for (const line of lines) {
      requireValue(!line.includes('\r') && bytes(line) <= limits.line_bytes, 'invalid_text');
      if (!line.trim()) continue;
      requireValue(++count <= limits.entries, 'invalid_text');
      const literal = line.trim();
      requireValue(/^https?:\/\//i.test(literal) && !literal.includes('\\'), 'unsupported_source');
      let url;
      try { url = new URL(literal); } catch { throw new CaptureError('unsupported_source'); }
      requireValue(url.hostname && !url.username && !url.password, 'unsupported_source');
    }
    requireValue(count > 0, 'invalid_text');
    return count;
  }
  function request(op, id, fields = {}) {
    requireValue(isUuid(id), 'invalid_request');
    const value = {v: 1, request_id: id, op, ...fields};
    requireValue(bytes(JSON.stringify(value)) <= limits.frame_bytes, 'frame_limit');
    return value;
  }
  function matchesObject(value, expected) {
    return keysAre(value, Object.keys(expected)) && Object.entries(expected).every(([key, v]) => value[key] === v);
  }
  function checkReply(reply, sent) {
    const valid = condition => requireValue(condition, 'invalid_response');
    valid(reply && bytes(JSON.stringify(reply)) <= limits.frame_bytes && reply.v === 1
      && isUuid(reply.request_id) && reply.request_id === sent.request_id);
    if (reply.result === 'error') {
      valid(keysAre(reply, ['v','request_id','result','code','action','outcome'])
        && hostCodes.includes(reply.code)
        && ['correct_input','open_liquid','retry_same_capture','reconcile_binding','review_in_liquid'].includes(reply.action)
        && ['not_dispatched','unknown','rejected'].includes(reply.outcome)
        && (!terminal(reply.code) || reply.outcome === 'rejected'));
    } else if (sent.op === 'hello') {
      valid(keysAre(reply, ['v','request_id','result','binding_id','daemon','ipc_version','capabilities','limits'])
        && reply.result === 'hello' && isUuid(reply.binding_id) && reply.daemon === 'ready'
        && reviewedIpc.includes(reply.ipc_version) && matchesObject(reply.capabilities, capabilities) && matchesObject(reply.limits, limits));
    } else {
      valid(keysAre(reply, ['v','request_id','result','capture_id','batch_id','revision','entries',
        'accepted_entries','invalid_entries','durable','next_action']) && reply.result === 'review_record'
        && isUuid(reply.capture_id) && reply.capture_id === sent.capture_id && isUuid(reply.batch_id)
        && Number.isSafeInteger(reply.revision) && reply.revision > 0 && reply.durable === true
        && reply.next_action === 'review_in_liquid' && ['entries','accepted_entries','invalid_entries'].every(
          key => Number.isSafeInteger(reply[key]) && reply[key] >= 0 && reply[key] <= limits.entries)
        && reply.entries > 0 && reply.accepted_entries + reply.invalid_entries <= reply.entries);
    }
    return reply;
  }
  function validateState(input) {
    const valid = condition => requireValue(condition, 'storage_invalid');
    const legacy = input?.v === 1;
    valid(keysAre(input, legacy ? ['v','pending','receipts'] : ['v','pending','receipts','closed'])
      && [1,2].includes(input.v) && bytes(JSON.stringify(input)) <= maxStorage);
    const state = legacy ? {...input, v: 2, closed: []} : input;
    const ids = new Set();
    for (const list of [state.pending,state.receipts,state.closed]) {
      valid(Array.isArray(list) && list.length <= maxRecords);
      for (const item of list) {
        valid(isUuid(item?.capture_id) && !ids.has(item.capture_id));
        ids.add(item.capture_id);
      }
    }
    for (const item of state.pending) {
      valid(keysAre(item, ['capture_id','binding_id','status','text']) && isUuid(item.binding_id)
        && ['pending','transport_error','invalid_response',...hostCodes].includes(item.status));
      try {
        validateText(item.text);
        request('prepare_links', item.capture_id, {capture_id:item.capture_id, binding_id:item.binding_id, text:item.text});
      } catch { throw new CaptureError('storage_invalid'); }
    }
    for (const receipt of state.receipts) {
      valid(receipt.result === 'review_record');
      try { checkReply(receipt, {op:'prepare_links', request_id:receipt.request_id,capture_id:receipt.capture_id}); }
      catch { throw new CaptureError('storage_invalid'); }
    }
    for (const item of state.closed) {
      valid(keysAre(item, ['capture_id','binding_id','code']) && isUuid(item.binding_id) && terminal(item.code));
    }
    return state;
  }
  const failure = (code, item) => item ? {ok:false, code, pending_id:item.capture_id} : {ok:false, code};
  class Controller {
    constructor({storage, connect, uuid}) {
      this.storage = storage;
      this.connect = connect;
      this.uuid = uuid;
      this.busy = false;
    }
    async load() {
      const stored = await this.storage.get(storageKey);
      return Object.hasOwn(stored,storageKey) ? validateState(stored[storageKey]) : {v:2,pending:[],receipts:[],closed:[]};
    }
    async save(state) {
      validateState(state);
      try { await this.storage.set({[storageKey]:state}); }
      catch { throw new CaptureError('storage_failed'); }
    }
    async overview() {
      const {pending, receipts, closed} = await this.load();
      return {ok:true, busy:this.busy, pending:pending.map(({capture_id,binding_id,status}) =>
        ({capture_id,binding_id,status})), receipts, closed};
    }
    async act(command) {
      if (this.busy) return failure('busy');
      this.busy = true;
      let session, pending;
      try {
        const state = await this.load();
        let item;
        switch (command.op) {
          case 'prepare':
            validateText(command.text);
            item = state.pending.find(entry => entry.text === command.text);
            if (item) return failure('pending_capture_exists',item);
            requireValue(state.pending.length < maxRecords, 'capacity_exceeded');
            break;
          case 'retry':
          case 'close':
            item = state.pending.find(entry => entry.capture_id === command.capture_id);
            requireValue(item, 'reconcile_required');
            if (command.op === 'close') {
              requireValue(command.confirmed === true && terminal(item.status), 'reconcile_required');
              state.pending = state.pending.filter(entry => entry !== item);
              state.closed = [{capture_id:item.capture_id,binding_id:item.binding_id,code:item.status},
                ...state.closed].slice(0,maxRecords);
              await this.save(state);
              return {ok:true, closed:true};
            }
            requireValue(!terminal(item.status), 'reconcile_required');
            pending = item;
            break;
          case 'check': break;
          default: throw new CaptureError('invalid_request');
        }
        session = this.connect();
        const helloMessage = request('hello', this.uuid());
        const hello = checkReply(await session.exchange(helloMessage),helloMessage);
        if (hello.result === 'error') return failure(hello.code,item);
        if (command.op === 'check') return {ok:true,ready:true};
        if (item && item.binding_id !== hello.binding_id) return failure('binding_mismatch',item);
        const fresh = !item;
        item ??= {capture_id:this.uuid(),binding_id:hello.binding_id,text:command.text,status:'pending'};
        const message = request('prepare_links',this.uuid(),{capture_id:item.capture_id,binding_id:item.binding_id,text:item.text});
        if (fresh) {
          state.pending.push(item);
          requireValue(bytes(JSON.stringify(state)) <= maxStorage,'capacity_exceeded');
          await this.save(state);
          pending = item;
        }
        const reply = checkReply(await session.exchange(message),message);
        if (reply.result === 'error') {
          item.status = reply.code;
          await this.save(state);
          return failure(reply.code,item);
        }
        state.pending = state.pending.filter(entry => entry !== item);
        state.receipts = [reply,...state.receipts].slice(0,maxRecords);
        await this.save(state);
        return {ok:true,receipt:reply};
      } catch (error) {
        if (pending) return failure('outcome_unknown', pending);
        return failure(error instanceof CaptureError ? error.code : 'transport_error');
      } finally {
        try { session?.close(); } finally { this.busy = false; }
      }
    }
  }
  return {Controller,CaptureError,limits,capabilities,storageKey,isUuid,keysAre,validateText,checkReply,validateState,terminal};
})();
