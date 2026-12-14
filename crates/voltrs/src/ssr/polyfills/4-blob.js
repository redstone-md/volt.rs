// Blob, File, FormData, multipart bodies and Headers.
// A fragment of the polyfills script: ssr/mod.rs joins the files of this folder in order inside one
// function, so they share its scope.
  /** Bytes of a buffer source as a `Uint8Array` view. */
  const toBytes = (value) =>
    value instanceof ArrayBuffer
      ? new Uint8Array(value)
      : new Uint8Array(value.buffer, value.byteOffset, value.byteLength);
  const concatBytes = (chunks) => {
    const out = new Uint8Array(chunks.reduce((n, c) => n + c.length, 0));
    let offset = 0;
    for (const chunk of chunks) {
      out.set(chunk, offset);
      offset += chunk.length;
    }
    return out;
  };
  const utf8 = (text) => new g.TextEncoder().encode(text);
  const fromUtf8 = (bytes) => new g.TextDecoder().decode(bytes);

  class Blob {
    constructor(parts = [], options = {}) {
      const chunks = [];
      for (const part of parts) {
        if (part instanceof Blob) chunks.push(part._bytes);
        else if (part instanceof ArrayBuffer || ArrayBuffer.isView(part)) chunks.push(toBytes(part).slice());
        else chunks.push(utf8(String(part)));
      }
      this._bytes = concatBytes(chunks);
      this.type = options.type ? String(options.type).toLowerCase() : "";
    }
    get size() {
      return this._bytes.length;
    }
    slice(start = 0, end = this.size, type = "") {
      const blob = new Blob([], { type });
      blob._bytes = this._bytes.slice(start, end);
      return blob;
    }
    async text() {
      return fromUtf8(this._bytes);
    }
    async arrayBuffer() {
      return this._bytes.slice().buffer;
    }
    async bytes() {
      return this._bytes.slice();
    }
    stream() {
      const bytes = this._bytes.slice();
      return new g.ReadableStream({
        start(controller) {
          if (bytes.length) controller.enqueue(bytes);
          controller.close();
        },
      });
    }
  }
  g.Blob ??= Blob;
  g.File ??= class File extends g.Blob {
    constructor(parts, name, options = {}) {
      super(parts, options);
      this.name = String(name);
      this.lastModified = options.lastModified ?? Date.now();
    }
  };

  class FormData {
    constructor() {
      this._ = [];
    }
    _value(value, filename) {
      if (!(value instanceof g.Blob)) return String(value);
      if (filename === undefined && value instanceof g.File) return value;
      return new g.File([value], filename ?? "blob", { type: value.type });
    }
    append(name, value, filename) {
      this._.push([String(name), this._value(value, filename)]);
    }
    set(name, value, filename) {
      this.delete(name);
      this.append(name, value, filename);
    }
    delete(name) {
      this._ = this._.filter(([k]) => k !== String(name));
    }
    get(name) {
      const entry = this._.find(([k]) => k === String(name));
      return entry ? entry[1] : null;
    }
    getAll(name) {
      return this._.filter(([k]) => k === String(name)).map(([, v]) => v);
    }
    has(name) {
      return this._.some(([k]) => k === String(name));
    }
    forEach(fn, self) {
      for (const [k, v] of this._) fn.call(self, v, k, this);
    }
    keys() {
      return this._.map(([k]) => k)[Symbol.iterator]();
    }
    values() {
      return this._.map(([, v]) => v)[Symbol.iterator]();
    }
    entries() {
      return this._.map((e) => [...e])[Symbol.iterator]();
    }
    [Symbol.iterator]() {
      return this.entries();
    }
  }
  g.FormData ??= FormData;

  /** `multipart/form-data` body of a form, with its boundary. */
  const multipart = (form) => {
    const boundary = `----volt${Math.random().toString(16).slice(2)}${Math.random().toString(16).slice(2)}`;
    const quote = (s) => s.replace(/"/g, "%22").replace(/\r?\n/g, "%0A");
    const chunks = [];
    for (const [name, value] of form) {
      let head = `--${boundary}\r\nContent-Disposition: form-data; name="${quote(name)}"`;
      if (typeof value === "string") {
        chunks.push(utf8(`${head}\r\n\r\n${value}\r\n`));
        continue;
      }
      head += `; filename="${quote(value.name)}"\r\nContent-Type: ${value.type || "application/octet-stream"}\r\n\r\n`;
      chunks.push(utf8(head), value._bytes, utf8("\r\n"));
    }
    chunks.push(utf8(`--${boundary}--\r\n`));
    return { bytes: concatBytes(chunks), type: `multipart/form-data; boundary=${boundary}` };
  };

  const indexOfBytes = (haystack, needle, from) => {
    outer: for (let i = from; i <= haystack.length - needle.length; i++) {
      for (let j = 0; j < needle.length; j++) if (haystack[i + j] !== needle[j]) continue outer;
      return i;
    }
    return -1;
  };

  /** Parses a `multipart/form-data` body. */
  const parseMultipart = (bytes, boundary) => {
    const form = new g.FormData();
    const delimiter = utf8(`--${boundary}`);
    let start = indexOfBytes(bytes, delimiter, 0);
    while (start >= 0) {
      const partStart = start + delimiter.length + 2;
      const end = indexOfBytes(bytes, delimiter, partStart);
      if (end < 0 || bytes[start + delimiter.length] === 45) break;
      const part = bytes.subarray(partStart, end - 2);
      const split = indexOfBytes(part, utf8("\r\n\r\n"), 0);
      const head = fromUtf8(part.subarray(0, split < 0 ? part.length : split));
      const content = split < 0 ? new Uint8Array(0) : part.subarray(split + 4);
      const name = head.match(/name="([^"]*)"/i)?.[1];
      const filename = head.match(/filename="([^"]*)"/i)?.[1];
      const type = head.match(/content-type:\s*([^\r\n]+)/i)?.[1] ?? "";
      if (name !== undefined) {
        form.append(name, filename === undefined ? fromUtf8(content) : new g.File([content], filename, { type }));
      }
      start = end;
    }
    return form;
  };

  const normalizeName = (name) => {
    const text = String(name).toLowerCase();
    if (!/^[!#$%&'*+\-.^_`|~0-9a-z]+$/.test(text)) throw new TypeError(`Invalid header name: ${name}`);
    return text;
  };
  const normalizeValue = (value) => String(value).replace(/^[\t\n\r ]+|[\t\n\r ]+$/g, "");

  class Headers {
    constructor(init) {
      this._ = [];
      if (init instanceof Headers) this._ = init._.map((e) => [...e]);
      else if (init && typeof init[Symbol.iterator] === "function") {
        for (const pair of init) {
          const [name, value] = [...pair];
          this.append(name, value);
        }
      } else if (init) for (const name of Object.keys(init)) this.append(name, init[name]);
    }
    append(name, value) {
      this._.push([normalizeName(name), normalizeValue(value)]);
    }
    set(name, value) {
      const key = normalizeName(name);
      const index = this._.findIndex(([k]) => k === key);
      if (index < 0) return this.append(name, value);
      this._[index] = [key, normalizeValue(value)];
      this._ = this._.filter(([k], i) => k !== key || i <= index);
    }
    delete(name) {
      const key = normalizeName(name);
      this._ = this._.filter(([k]) => k !== key);
    }
    get(name) {
      const key = normalizeName(name);
      const values = this._.filter(([k]) => k === key).map(([, v]) => v);
      return values.length ? values.join(", ") : null;
    }
    getSetCookie() {
      return this._.filter(([k]) => k === "set-cookie").map(([, v]) => v);
    }
    has(name) {
      const key = normalizeName(name);
      return this._.some(([k]) => k === key);
    }
    /** Sorted, combined entries as the Fetch standard iterates them; `set-cookie` values stay separate. */
    entries() {
      const names = [...new Set(this._.map(([k]) => k))].sort();
      const out = [];
      for (const name of names) {
        if (name === "set-cookie") for (const value of this.getSetCookie()) out.push([name, value]);
        else out.push([name, this.get(name)]);
      }
      return out[Symbol.iterator]();
    }
    keys() {
      return [...this.entries()].map(([k]) => k)[Symbol.iterator]();
    }
    values() {
      return [...this.entries()].map(([, v]) => v)[Symbol.iterator]();
    }
    forEach(fn, self) {
      for (const [k, v] of this.entries()) fn.call(self, v, k, this);
    }
    [Symbol.iterator]() {
      return this.entries();
    }
  }
  g.Headers ??= Headers;
