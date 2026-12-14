// URLSearchParams and URL.
// A fragment of the polyfills script: ssr/mod.rs joins the files of this folder in order inside one
// function, so they share its scope.
  const formEncode = (x) => encodeURIComponent(x).replace(/%20/g, "+").replace(/[!'()~]/g, (c) => `%${c.charCodeAt(0).toString(16).toUpperCase()}`);
  const formDecode = (x) => {
    const s = x.replace(/\+/g, " ");
    try {
      return decodeURIComponent(s);
    } catch {
      return s;
    }
  };

  class URLSearchParams {
    constructor(init = "") {
      this._ = [];
      this._url = null;
      if (typeof init === "string") this._parse(init);
      else if (init instanceof URLSearchParams) this._ = init._.map((e) => [...e]);
      else if (init && typeof init[Symbol.iterator] === "function") {
        for (const pair of init) {
          const [k, v] = [...pair];
          this._.push([String(k), String(v)]);
        }
      } else if (init) {
        for (const k of Object.keys(init)) this._.push([k, String(init[k])]);
      }
    }
    _parse(text) {
      this._ = [];
      for (const part of String(text).replace(/^\?/, "").split("&")) {
        if (!part) continue;
        const index = part.indexOf("=");
        const [k, v] = index < 0 ? [part, ""] : [part.slice(0, index), part.slice(index + 1)];
        this._.push([formDecode(k), formDecode(v)]);
      }
    }
    /** Writes changes back to the URL this object belongs to. */
    _changed() {
      if (this._url) this._url._search = this._.length ? `?${this}` : "";
    }
    get size() {
      return this._.length;
    }
    append(k, v) {
      this._.push([String(k), String(v)]);
      this._changed();
    }
    delete(k, v) {
      this._ = this._.filter(([x, y]) => x !== String(k) || (v !== undefined && y !== String(v)));
      this._changed();
    }
    get(k) {
      const e = this._.find(([x]) => x === String(k));
      return e ? e[1] : null;
    }
    getAll(k) {
      return this._.filter(([x]) => x === String(k)).map(([, v]) => v);
    }
    has(k, v) {
      return this._.some(([x, y]) => x === String(k) && (v === undefined || y === String(v)));
    }
    set(k, v) {
      const key = String(k);
      const index = this._.findIndex(([x]) => x === key);
      if (index < 0) this._.push([key, String(v)]);
      else {
        this._[index] = [key, String(v)];
        this._ = this._.filter(([x], i) => x !== key || i <= index);
      }
      this._changed();
    }
    sort() {
      this._.sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0));
      this._changed();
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
    toString() {
      return this._.map(([k, v]) => `${formEncode(k)}=${formEncode(v)}`).join("&");
    }
  }
  g.URLSearchParams ??= URLSearchParams;

  const DEFAULT_PORTS = { "http:": "80", "https:": "443", "ws:": "80", "wss:": "443" };

  /** Resolves `.` and `..` segments of an absolute path. */
  const normalizePath = (path) => {
    const out = [];
    const parts = path.split("/");
    for (let i = 0; i < parts.length; i++) {
      const part = parts[i];
      const last = i === parts.length - 1;
      if (part === "..") {
        if (out.length > 1) out.pop();
        if (last) out.push("");
      } else if (part === ".") {
        if (last) out.push("");
      } else out.push(part);
    }
    const joined = out.join("/");
    return joined.startsWith("/") ? joined : `/${joined}`;
  };
  const encodePath = (path) => path.replace(/[^A-Za-z0-9\-._~!$&'()*+,;=:@/%]/g, (c) => encodeURIComponent(c));

  /** WHATWG URL for special schemes (`http`, `https`, ...) and opaque ones such as `data:` or `mailto:`. */
  class URL {
    constructor(input, base) {
      const text = String(input).trim();
      const absolute = /^[a-z][a-z0-9+.-]*:/i.test(text);
      if (!absolute) {
        if (base === undefined) throw new TypeError(`Invalid URL: ${input}`);
        const b = base instanceof URL ? base : new URL(base);
        if (!b._special) throw new TypeError(`Invalid URL: ${input}`);
        let resolved;
        if (text.startsWith("//")) resolved = `${b.protocol}${text}`;
        else if (text.startsWith("/")) resolved = `${b.origin}${text}`;
        else if (text.startsWith("?")) resolved = `${b.origin}${b.pathname}${text}`;
        else if (text.startsWith("#")) resolved = `${b.origin}${b.pathname}${b.search}${text}`;
        else if (text === "") resolved = `${b.origin}${b.pathname}${b.search}`;
        else resolved = `${b.origin}${b.pathname.replace(/[^/]*$/, "")}${text}`;
        this._set(resolved);
        return;
      }
      this._set(text);
    }
    _set(text) {
      const special = text.match(/^([a-z][a-z0-9+.-]*:)\/\/(?:([^@/?#]*)@)?([^/?#]*)([^?#]*)(\?[^#]*)?(#.*)?$/i);
      if (special) {
        this._special = true;
        this._protocol = special[1].toLowerCase();
        const [user = "", pass = ""] = (special[2] ?? "").split(":");
        this.username = user;
        this.password = pass;
        this.host = special[3];
        this._pathname = normalizePath(encodePath(special[4] || "/"));
        this.search = special[5] ?? "";
        this.hash = special[6] ?? "";
        return;
      }
      const opaque = text.match(/^([a-z][a-z0-9+.-]*:)([^?#]*)(\?[^#]*)?(#.*)?$/i);
      if (!opaque) throw new TypeError(`Invalid URL: ${text}`);
      this._special = false;
      this._protocol = opaque[1].toLowerCase();
      this.username = "";
      this.password = "";
      this._hostname = "";
      this._port = "";
      this._pathname = opaque[2];
      this.search = opaque[3] ?? "";
      this.hash = opaque[4] ?? "";
    }
    get protocol() {
      return this._protocol;
    }
    set protocol(value) {
      const protocol = String(value).replace(/:?$/, ":").toLowerCase();
      if (/^[a-z][a-z0-9+.-]*:$/.test(protocol)) this._protocol = protocol;
    }
    get hostname() {
      return this._hostname;
    }
    set hostname(value) {
      this._hostname = String(value).toLowerCase();
    }
    get port() {
      return this._port;
    }
    set port(value) {
      const port = String(value).replace(/\D.*$/, "");
      this._port = port === DEFAULT_PORTS[this._protocol] ? "" : port;
    }
    get host() {
      return this._port ? `${this._hostname}:${this._port}` : this._hostname;
    }
    set host(value) {
      const match = String(value).match(/^(\[[^\]]*\]|[^:]*)(?::(\d*))?$/);
      if (!match) return;
      this.hostname = match[1];
      this.port = match[2] ?? "";
    }
    get pathname() {
      return this._pathname;
    }
    set pathname(value) {
      const path = String(value);
      this._pathname = this._special ? normalizePath(encodePath(path.startsWith("/") ? path : `/${path}`)) : path;
    }
    get search() {
      return this._search;
    }
    set search(value) {
      const search = String(value);
      this._search = search === "" || search === "?" ? "" : search.startsWith("?") ? search : `?${search}`;
      if (!this._params) {
        this._params = new g.URLSearchParams(this._search);
        this._params._url = this;
      } else this._params._parse(this._search);
    }
    get searchParams() {
      return this._params;
    }
    get hash() {
      return this._hash;
    }
    set hash(value) {
      const hash = String(value);
      this._hash = hash === "" || hash === "#" ? "" : hash.startsWith("#") ? hash : `#${hash}`;
    }
    get origin() {
      return this._special ? `${this._protocol}//${this.host}` : "null";
    }
    get href() {
      if (!this._special) return `${this._protocol}${this._pathname}${this._search}${this._hash}`;
      const credentials = this.username ? `${this.username}${this.password ? `:${this.password}` : ""}@` : "";
      return `${this._protocol}//${credentials}${this.host}${this._pathname}${this._search}${this._hash}`;
    }
    set href(value) {
      this._set(String(value));
    }
    toString() {
      return this.href;
    }
    toJSON() {
      return this.href;
    }
    static canParse(input, base) {
      try {
        new URL(input, base);
        return true;
      } catch {
        return false;
      }
    }
  }
  g.URL ??= URL;
