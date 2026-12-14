// Request, Response and fetch.
// A fragment of the polyfills script: ssr/mod.rs joins the files of this folder in order inside one
// function, so they share its scope.
  /** Turns a body init into bytes or a stream, with the content type it implies. */
  const extractBody = (body) => {
    if (body == null) return { bytes: null, stream: null, type: null };
    if (typeof body === "string") return { bytes: utf8(body), type: "text/plain;charset=UTF-8" };
    if (body instanceof g.URLSearchParams) {
      return { bytes: utf8(body.toString()), type: "application/x-www-form-urlencoded;charset=UTF-8" };
    }
    if (body instanceof g.FormData) return multipart(body);
    if (body instanceof g.Blob) return { bytes: body._bytes.slice(), type: body.type || null };
    if (body instanceof ArrayBuffer || ArrayBuffer.isView(body)) return { bytes: toBytes(body).slice(), type: null };
    if (body instanceof g.ReadableStream) return { stream: body, type: null };
    return { bytes: utf8(String(body)), type: "text/plain;charset=UTF-8" };
  };

  const readStream = async (stream) => {
    const chunks = [];
    for await (const chunk of stream) {
      chunks.push(typeof chunk === "string" ? utf8(chunk) : toBytes(chunk));
    }
    return concatBytes(chunks);
  };

  /** The body of a `Request` or `Response`: bytes, or a stream read once on demand. */
  class Body {
    _init(body, headers) {
      const extracted = extractBody(body);
      this._bytes = extracted.bytes ?? null;
      this._stream = extracted.stream ?? null;
      this._used = false;
      if (extracted.type && !headers.has("content-type")) headers.set("content-type", extracted.type);
    }
    get bodyUsed() {
      return this._used;
    }
    get body() {
      if (this._stream) return this._stream;
      if (this._bytes === null) return null;
      const bytes = this._bytes;
      this._stream = new g.ReadableStream({
        start(controller) {
          if (bytes.length) controller.enqueue(bytes);
          controller.close();
        },
      });
      this._bytes = null;
      return this._stream;
    }
    async _consume() {
      if (this._used) throw new TypeError("Body has already been consumed");
      this._used = true;
      if (this._stream) return readStream(this._stream);
      return this._bytes ?? new Uint8Array(0);
    }
    async bytes() {
      return (await this._consume()).slice();
    }
    async arrayBuffer() {
      return (await this._consume()).slice().buffer;
    }
    async text() {
      return fromUtf8(await this._consume());
    }
    async json() {
      return JSON.parse(await this.text());
    }
    async blob() {
      return new g.Blob([await this._consume()], { type: this.headers.get("content-type") ?? "" });
    }
    async formData() {
      const type = this.headers.get("content-type") ?? "";
      const bytes = await this._consume();
      const boundary = type.match(/boundary=(?:"([^"]+)"|([^;]+))/i);
      if (/^multipart\/form-data/i.test(type) && boundary) return parseMultipart(bytes, boundary[1] ?? boundary[2]);
      if (!/^application\/x-www-form-urlencoded/i.test(type)) throw new TypeError("Could not parse content as FormData");
      const form = new g.FormData();
      for (const [k, v] of new g.URLSearchParams(fromUtf8(bytes))) form.append(k, v);
      return form;
    }
    _cloneBody() {
      if (this._used) throw new TypeError("Body has already been consumed");
      if (!this._stream) return this._bytes ? this._bytes.slice() : null;
      const [a, b] = teeStream(this._stream);
      this._stream = a;
      return b;
    }
  }

  /** Two streams with the chunks of one; the source is read as either side pulls. */
  const teeStream = (source) => {
    const reader = source.getReader();
    const queues = [[], []];
    const controllers = [];
    let reading = null;
    const pull = (side) => {
      if (queues[side].length) {
        controllers[side].enqueue(queues[side].shift());
        return;
      }
      reading ??= reader.read().then(({ done, value }) => {
        reading = null;
        for (const i of [0, 1]) {
          if (done) controllers[i].close();
          else if (i === side) controllers[i].enqueue(value);
          else queues[i].push(value);
        }
      });
      return reading;
    };
    const branch = (side) =>
      new g.ReadableStream({
        start(controller) {
          controllers[side] = controller;
        },
        pull: () => pull(side),
      });
    return [branch(0), branch(1)];
  };

  const METHODS = ["DELETE", "GET", "HEAD", "OPTIONS", "POST", "PUT", "PATCH"];

  class Request extends Body {
    constructor(input, init = {}) {
      super();
      const source = input instanceof Request ? input : null;
      this.url = source ? source.url : new g.URL(String(input)).href;
      const method = String(init.method ?? source?.method ?? "GET");
      this.method = METHODS.includes(method.toUpperCase()) ? method.toUpperCase() : method;
      this.headers = new g.Headers(init.headers ?? source?.headers);
      this.redirect = init.redirect ?? source?.redirect ?? "follow";
      this.signal = init.signal ?? source?.signal ?? new g.AbortController().signal;
      this.cache = init.cache ?? source?.cache ?? "default";
      this.credentials = init.credentials ?? source?.credentials ?? "same-origin";
      this.mode = init.mode ?? source?.mode ?? "cors";
      this.referrer = init.referrer ?? source?.referrer ?? "about:client";
      this.integrity = init.integrity ?? "";
      this.keepalive = init.keepalive ?? false;
      this.duplex = init.duplex ?? "half";
      const body = "body" in init ? init.body : source ? source._cloneBody() : null;
      if (body != null && (this.method === "GET" || this.method === "HEAD")) {
        throw new TypeError("Request with GET/HEAD method cannot have body");
      }
      this._init(body, this.headers);
    }
    clone() {
      return new Request(this);
    }
  }
  g.Request ??= Request;

  const REDIRECTS = [301, 302, 303, 307, 308];

  class Response extends Body {
    constructor(body = null, init = {}) {
      super();
      const status = init.status ?? 200;
      if (!Number.isInteger(status) || status < 200 || status > 599) {
        throw new RangeError(`Response status ${status} is not in the range 200 to 599`);
      }
      this.status = status;
      this.statusText = String(init.statusText ?? "");
      this.headers = new g.Headers(init.headers);
      this.type = "default";
      this.url = init.url ?? "";
      this.redirected = init.redirected ?? false;
      if (body != null && [101, 204, 205, 304].includes(status)) {
        throw new TypeError(`Response with status ${status} cannot have a body`);
      }
      this._init(body, this.headers);
    }
    get ok() {
      return this.status >= 200 && this.status < 300;
    }
    clone() {
      const response = new this.constructor(this._cloneBody(), this);
      Object.assign(response, { type: this.type, url: this.url, redirected: this.redirected });
      return response;
    }
    static json(data, init = {}) {
      const text = JSON.stringify(data);
      if (text === undefined) throw new TypeError("Value is not JSON serializable");
      const headers = new g.Headers(init.headers);
      if (!headers.has("content-type")) headers.set("content-type", "application/json");
      return new this(text, { ...init, headers });
    }
    static redirect(url, status = 302) {
      if (!REDIRECTS.includes(status)) throw new RangeError(`Invalid redirect status ${status}`);
      const location = url instanceof g.URL ? url.href : String(url);
      return new this(null, { status, headers: { location } });
    }
    static error() {
      const response = new this(null, { status: 200 });
      response.status = 0;
      response.type = "error";
      return response;
    }
  }
  g.Response ??= Response;

  const pending = new Map();
  const abortError = (signal) =>
    signal.reason ?? Object.assign(new Error("This operation was aborted"), { name: "AbortError" });

  /** `fetch` backed by the Rust HTTP client; `[server] fetch_allow` decides which hosts it reaches. */
  g.fetch ??= async (input, init) => {
    const request = new g.Request(input, init);
    if (request.signal.aborted) throw abortError(request.signal);
    const body = request._stream || request._bytes ? await request._consume() : null;
    const head = { url: request.url, method: request.method, headers: request.headers._, redirect: request.redirect };
    return new Promise((resolve, reject) => {
      const id = host.fetch(JSON.stringify(head), body);
      const onAbort = () => {
        pending.delete(id);
        reject(abortError(request.signal));
      };
      request.signal.addEventListener("abort", onAbort, { once: true });
      pending.set(id, {
        resolve,
        reject,
        done: () => request.signal.removeEventListener("abort", onAbort),
      });
    });
  };
  /** Renders an `ImageResponse` tree (`volt-rs/og`) on the host, which delivers the image like a response. */
  if (host.og) {
    g.__volt_og = (request, buffers) =>
      new Promise((resolve, reject) => {
        const id = host.og(request, buffers);
        pending.set(id, { resolve, reject, done: () => {} });
      });
  }
  /** Called by the worker when the response of `fetch` request `id` arrived, or the request failed. */
  g.__volt_fetched = (id, head, body, error) => {
    const entry = pending.get(id);
    if (!entry) return;
    pending.delete(id);
    entry.done();
    if (error !== null) return entry.reject(new TypeError(error));
    const meta = JSON.parse(head);
    const empty = [101, 204, 205, 304].includes(meta.status);
    const response = new g.Response(empty ? null : body, {
      status: meta.status < 200 ? 200 : meta.status,
      statusText: meta.statusText,
      headers: meta.headers,
      url: meta.url,
      redirected: meta.redirected,
    });
    response.status = meta.status;
    entry.resolve(response);
  };
  g.process ??= { env: {} };
  g.process.env.NODE_ENV ??= host.env;
