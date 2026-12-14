// Console, timers, performance, text encoding, base64 and crypto.
// A fragment of the polyfills script: ssr/mod.rs joins the files of this folder in order inside one
// function, so they share its scope.
  const g = globalThis;
  const host = g.__volt_host;

  const format = (args) =>
    args
      .map((a) => {
        if (typeof a === "string") return a;
        if (a instanceof Error) return a.stack || String(a);
        try {
          return JSON.stringify(a);
        } catch {
          return String(a);
        }
      })
      .join(" ");
  g.console = {};
  for (const level of ["log", "info", "warn", "error", "debug", "trace"]) {
    g.console[level] = (...args) => host.log(level, format(args));
  }

  // Timers follow the wall clock: the worker sleeps until the next one is due, so a delayed promise
  // resolves when it would in a browser and its Suspense boundary streams at that moment.
  const timers = new Map();
  let timerId = 0;
  g.setTimeout = (fn, delay = 0, ...args) => {
    const id = ++timerId;
    timers.set(id, { fn, args, due: host.now() + Math.max(0, Number(delay) || 0), seq: id });
    return id;
  };
  g.clearTimeout = (id) => void timers.delete(id);
  g.setInterval = g.setTimeout;
  g.clearInterval = g.clearTimeout;
  g.setImmediate = (fn, ...args) => g.setTimeout(fn, 0, ...args);
  g.clearImmediate = g.clearTimeout;
  g.queueMicrotask ??= (fn) => void Promise.resolve().then(fn);
  /** Runs the earliest due timer and returns 0, else the milliseconds until the next one (-1 when there is none). */
  g.__volt_tick = () => {
    let next = null;
    for (const entry of timers) {
      const [, timer] = entry;
      if (!next || timer.due < next[1].due || (timer.due === next[1].due && timer.seq < next[1].seq)) next = entry;
    }
    if (!next) return -1;
    const wait = next[1].due - host.now();
    if (wait > 0) return Math.ceil(wait);
    timers.delete(next[0]);
    if (typeof next[1].fn === "function") next[1].fn(...next[1].args);
    return 0;
  };

  g.MessageChannel ??= class MessageChannel {
    constructor() {
      const make = () => ({ onmessage: null, postMessage: null, close() {} });
      this.port1 = make();
      this.port2 = make();
      this.port1.postMessage = (data) => g.setTimeout(() => this.port2.onmessage?.({ data }));
      this.port2.postMessage = (data) => g.setTimeout(() => this.port1.onmessage?.({ data }));
    }
  };

  const start = host.now();
  g.performance ??= { now: () => host.now() - start, timeOrigin: start, mark() {}, measure() {} };

  /** UTF-8 bytes of `s` from code unit `start` to `end`; lone surrogates become U+FFFD as in browsers. */
  const encodeUtf8 = (s, start = 0, end = s.length) => {
    const out = new Uint8Array((end - start) * 3);
    let n = 0;
    for (let i = start; i < end; i++) {
      let c = s.charCodeAt(i);
      if (c >= 0xd800 && c <= 0xdbff && i + 1 < end) {
        const low = s.charCodeAt(i + 1);
        if (low >= 0xdc00 && low <= 0xdfff) {
          c = 0x10000 + ((c - 0xd800) << 10) + (low - 0xdc00);
          i++;
        }
      }
      if (c >= 0xd800 && c <= 0xdfff) c = 0xfffd;
      if (c < 0x80) out[n++] = c;
      else if (c < 0x800) {
        out[n++] = 0xc0 | (c >> 6);
        out[n++] = 0x80 | (c & 63);
      } else if (c < 0x10000) {
        out[n++] = 0xe0 | (c >> 12);
        out[n++] = 0x80 | ((c >> 6) & 63);
        out[n++] = 0x80 | (c & 63);
      } else {
        out[n++] = 0xf0 | (c >> 18);
        out[n++] = 0x80 | ((c >> 12) & 63);
        out[n++] = 0x80 | ((c >> 6) & 63);
        out[n++] = 0x80 | (c & 63);
      }
    }
    return out.slice(0, n);
  };
  g.TextEncoder ??= class TextEncoder {
    get encoding() {
      return "utf-8";
    }
    encode(input = "") {
      const s = String(input);
      return host.encode(s) ?? encodeUtf8(s);
    }
    encodeInto(input, dest) {
      const s = String(input);
      const whole = host.encode(s);
      if (whole && whole.length <= dest.length) {
        dest.set(whole);
        return { read: s.length, written: whole.length };
      }
      let read = 0;
      let written = 0;
      while (read < s.length) {
        const c = s.charCodeAt(read);
        const units = c >= 0xd800 && c <= 0xdbff && read + 1 < s.length ? 2 : 1;
        const bytes = encodeUtf8(s, read, read + units);
        if (written + bytes.length > dest.length) break;
        dest.set(bytes, written);
        written += bytes.length;
        read += units;
      }
      return { read, written };
    }
  };
  /** Length of a UTF-8 sequence cut off at the end of `bytes`, kept back for the next streamed chunk. */
  const incompleteTail = (bytes) => {
    for (let back = 1; back <= Math.min(3, bytes.length); back++) {
      const b = bytes[bytes.length - back];
      if ((b & 0xc0) === 0x80) continue;
      const size = b >= 0xf0 ? 4 : b >= 0xe0 ? 3 : b >= 0xc0 ? 2 : 1;
      return size > back ? back : 0;
    }
    return 0;
  };
  g.TextDecoder ??= class TextDecoder {
    constructor() {
      this.pending = new Uint8Array(0);
    }
    get encoding() {
      return "utf-8";
    }
    decode(input, options) {
      const view = !input
        ? new Uint8Array(0)
        : ArrayBuffer.isView(input)
          ? new Uint8Array(input.buffer, input.byteOffset, input.byteLength)
          : new Uint8Array(input);
      let bytes = view;
      if (this.pending.length) {
        bytes = new Uint8Array(this.pending.length + view.length);
        bytes.set(this.pending);
        bytes.set(view, this.pending.length);
      }
      const tail = options?.stream ? incompleteTail(bytes) : 0;
      this.pending = bytes.slice(bytes.length - tail);
      return host.decode(bytes.subarray(0, bytes.length - tail));
    }
  };

  const b64 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  g.btoa ??= (input) => {
    const s = String(input);
    let out = "";
    for (let i = 0; i < s.length; i += 3) {
      const n = (s.charCodeAt(i) << 16) | ((s.charCodeAt(i + 1) || 0) << 8) | (s.charCodeAt(i + 2) || 0);
      out += b64[(n >> 18) & 63] + b64[(n >> 12) & 63];
      out += i + 1 < s.length ? b64[(n >> 6) & 63] : "=";
      out += i + 2 < s.length ? b64[n & 63] : "=";
    }
    return out;
  };
  g.atob ??= (input) => {
    const s = String(input).replace(/[^A-Za-z0-9+/]/g, "");
    let out = "";
    for (let i = 0; i < s.length; i += 4) {
      const n = (b64.indexOf(s[i]) << 18) | (b64.indexOf(s[i + 1]) << 12) | ((b64.indexOf(s[i + 2]) & 63) << 6) | (b64.indexOf(s[i + 3]) & 63);
      out += String.fromCharCode((n >> 16) & 255);
      if (s[i + 2] !== undefined) out += String.fromCharCode((n >> 8) & 255);
      if (s[i + 3] !== undefined) out += String.fromCharCode(n & 255);
    }
    return out;
  };

  g.structuredClone ??= (value) => (value === undefined ? undefined : JSON.parse(JSON.stringify(value)));
  g.crypto ??= {
    getRandomValues(array) {
      for (let i = 0; i < array.length; i++) array[i] = Math.floor(Math.random() * 256);
      return array;
    },
    randomUUID() {
      const h = [...this.getRandomValues(new Uint8Array(16))].map((b) => b.toString(16).padStart(2, "0")).join("");
      return `${h.slice(0, 8)}-${h.slice(8, 12)}-4${h.slice(13, 16)}-a${h.slice(17, 20)}-${h.slice(20, 32)}`;
    },
  };
