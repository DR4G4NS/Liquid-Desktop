'use strict';
globalThis.openLiquidPort = (runtime, timeoutMs = 35000) => {
  const error = () => new LiquidCapture.CaptureError('transport_error');
  let pending, closed = false;
  const port = runtime.connectNative('liquid.native_host');
  function settle(ok, value) {
    if (!pending) return;
    const current = pending;
    pending = null;
    clearTimeout(current.timer);
    if (ok) current.resolve(value); else current.reject(value);
  }
  function close() {
    if (closed) return;
    closed = true;
    settle(false,error());
    port.disconnect();
  }
  port.onDisconnect.addListener(() => {
    void runtime.lastError;
    closed = true;
    settle(false,error());
  });
  port.onMessage.addListener(value => {
    if (!pending) { close(); return; }
    settle(true,value);
  });
  return {
    close,
    exchange(value) {
      if (pending || closed) return Promise.reject(error());
      return new Promise((resolve, reject) => {
        pending = {resolve,reject,timer:setTimeout(close, timeoutMs)};
        try { port.postMessage(value); } catch { close(); }
      });
    }
  };
};
