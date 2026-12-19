// afk-core (core/, built for wasm32-unknown-unknown) in a browser, a worker or Node.
// The same JSON requests as the C ABI the terminal game calls through ctypes:
//   const core = await AfkCore.load(bytesOrUrl)
//   core.call('afk_action', requestObject)  -> reply object, or null (the
//   request is one the Rust core leaves to the reference game)
// Strings are passed as UTF-8 with a trailing NUL; results are read back and
// released with afk_free. A trap (a Rust panic) reloads the module, since its
// memory may be mid-change, and the call answers null.
(function (root) {
  'use strict';
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();

  // The local calendar day of second t, as Python's date.fromtimestamp reads
  // it: year·100000 + month·1000 + day·10 + weekday (Monday 0), or -1.
  function localDay(t) {
    const d = new Date(t * 1000);
    if (Number.isNaN(d.getTime())) return -1;
    return d.getFullYear() * 100000 + (d.getMonth() + 1) * 1000 + d.getDate() * 10 + (d.getDay() + 6) % 7;
  }

  async function instantiate(source) {
    let bytes = source;
    if (typeof source === 'string') {
      const response = await fetch(source);
      if (!response.ok) throw new Error('afk-core: ' + response.status);
      bytes = await response.arrayBuffer();
    }
    const { instance } = await WebAssembly.instantiate(bytes, { env: { afk_host_local_day: localDay } });
    return { bytes, exports: instance.exports };
  }

  class Core {
    constructor(bytes, exports) {
      this.bytes = bytes;
      this.exports = exports;
    }

    static async load(source) {
      const { bytes, exports } = await instantiate(source);
      return new Core(bytes, exports);
    }

    async reload() {
      this.exports = (await instantiate(this.bytes)).exports;
    }

    // Raw text in, raw text out: what the tests compare byte for byte.
    callText(name, text) {
      const x = this.exports;
      const fn = x[name];
      if (typeof fn !== 'function') throw new Error('afk-core: no ' + name);
      const data = encoder.encode(text);
      const size = data.length + 1;
      const ptr = x.afk_alloc(size);
      new Uint8Array(x.memory.buffer, ptr, size).set(data);
      new Uint8Array(x.memory.buffer, ptr + data.length, 1)[0] = 0;
      let out = 0;
      try {
        out = fn(ptr);
      } catch (error) {
        this.broken = error;
        return undefined; // a trap: the caller reloads
      }
      try {
        x.afk_dealloc(ptr, size);
      } catch (error) {
        this.broken = error;
      }
      if (!out) return null;
      const length = x.afk_len(out);
      const text2 = decoder.decode(new Uint8Array(x.memory.buffer, out, length).slice());
      x.afk_free(out);
      return text2;
    }

    async call(name, request) {
      const text = this.callText(name, JSON.stringify(request));
      if (text === undefined) {
        await this.reload();
        return null;
      }
      return text === null ? null : JSON.parse(text);
    }
  }

  const api = { Core, load: Core.load, localDay };
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.AfkCore = api;
})(typeof self !== 'undefined' ? self : globalThis);
