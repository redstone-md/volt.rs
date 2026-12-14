// EventTarget, AbortController and ReadableStream.
// A fragment of the polyfills script: ssr/mod.rs joins the files of this folder in order inside one
// function, so they share its scope.
  class EventTarget {
    constructor() {
      this._listeners = [];
    }
    addEventListener(type, listener, options) {
      if (typeof listener !== "function" && typeof listener?.handleEvent !== "function") return;
      const signal = options === Object(options) ? options.signal : undefined;
      if (signal?.aborted) return;
      this._listeners.push({ type, listener, once: options === Object(options) && options.once === true });
      signal?.addEventListener("abort", () => this.removeEventListener(type, listener), { once: true });
    }
    removeEventListener(type, listener) {
      this._listeners = this._listeners.filter((entry) => entry.type !== type || entry.listener !== listener);
    }
    dispatchEvent(event) {
      for (const entry of [...this._listeners]) {
        if (entry.type !== event.type) continue;
        if (entry.once) this.removeEventListener(entry.type, entry.listener);
        if (typeof entry.listener === "function") entry.listener.call(this, event);
        else entry.listener.handleEvent(event);
      }
      const handler = this[`on${event.type}`];
      if (typeof handler === "function") handler.call(this, event);
      return true;
    }
  }
  g.EventTarget ??= EventTarget;

  class AbortSignal extends EventTarget {
    constructor() {
      super();
      this.aborted = false;
      this.reason = undefined;
      this.onabort = null;
    }
    throwIfAborted() {
      if (this.aborted) throw this.reason;
    }
    static abort(reason) {
      const controller = new g.AbortController();
      controller.abort(reason);
      return controller.signal;
    }
  }
  g.AbortSignal ??= AbortSignal;
  g.AbortController ??= class AbortController {
    constructor() {
      this.signal = new AbortSignal();
    }
    abort(reason) {
      const signal = this.signal;
      if (signal.aborted) return;
      signal.aborted = true;
      signal.reason = reason ?? Object.assign(new Error("This operation was aborted"), { name: "AbortError" });
      signal.dispatchEvent({ type: "abort", target: signal });
    }
  };

  /** The part of WHATWG readable streams that `renderToReadableStream` and its readers use. */
  class ReadableStream {
    constructor(source = {}, strategy = {}) {
      this._source = source;
      this._queue = [];
      this._reads = [];
      this._state = "readable";
      this._closing = false;
      this._started = false;
      this._pulling = false;
      this._pullAgain = false;
      this._highWaterMark = strategy.highWaterMark ?? (source.type === "bytes" ? 0 : 1);
      this._reader = null;
      const stream = this;
      this._controller = {
        byobRequest: null,
        get desiredSize() {
          if (stream._state === "errored") return null;
          return stream._state === "closed" ? 0 : stream._highWaterMark - stream._queue.length;
        },
        enqueue(chunk) {
          if (stream._state !== "readable" || stream._closing) throw new TypeError("the stream is not readable");
          const read = stream._reads.shift();
          if (read) read.resolve({ value: chunk, done: false });
          else stream._queue.push(chunk);
          stream._pullIfNeeded();
        },
        close() {
          if (stream._state !== "readable" || stream._closing) return;
          stream._closing = true;
          if (stream._queue.length === 0) stream._close();
        },
        error(error) {
          stream._fail(error);
        },
      };
      Promise.resolve()
        .then(() => (typeof source.start === "function" ? source.start(this._controller) : undefined))
        .then(
          () => {
            this._started = true;
            this._pullIfNeeded();
          },
          (error) => this._fail(error),
        );
    }
    get locked() {
      return this._reader !== null;
    }
    _close() {
      this._state = "closed";
      for (const read of this._reads.splice(0)) read.resolve({ value: undefined, done: true });
      this._reader?._settle(null);
    }
    _fail(error) {
      if (this._state !== "readable") return;
      this._state = "errored";
      this._error = error;
      this._queue = [];
      for (const read of this._reads.splice(0)) read.reject(error);
      this._reader?._settle(error);
    }
    _pullIfNeeded() {
      if (!this._started || this._state !== "readable" || this._closing || typeof this._source.pull !== "function") return;
      if (this._reads.length === 0 && this._queue.length >= this._highWaterMark) return;
      if (this._pulling) {
        this._pullAgain = true;
        return;
      }
      this._pulling = true;
      Promise.resolve()
        .then(() => this._source.pull(this._controller))
        .then(
          () => {
            this._pulling = false;
            if (this._pullAgain) {
              this._pullAgain = false;
              this._pullIfNeeded();
            }
          },
          (error) => this._fail(error),
        );
    }
    _read() {
      if (this._queue.length > 0) {
        const value = this._queue.shift();
        if (this._closing && this._queue.length === 0) this._close();
        else this._pullIfNeeded();
        return Promise.resolve({ value, done: false });
      }
      if (this._state === "closed") return Promise.resolve({ value: undefined, done: true });
      if (this._state === "errored") return Promise.reject(this._error);
      return new Promise((resolve, reject) => {
        this._reads.push({ resolve, reject });
        this._pullIfNeeded();
      });
    }
    cancel(reason) {
      if (this._state === "closed") return Promise.resolve();
      if (this._state === "errored") return Promise.reject(this._error);
      this._queue = [];
      this._close();
      const cancel = typeof this._source.cancel === "function" ? this._source.cancel(reason) : undefined;
      return Promise.resolve(cancel).then(() => undefined);
    }
    getReader() {
      if (this._reader) throw new TypeError("the stream is locked to a reader");
      const stream = this;
      let settle;
      const closed = new Promise((resolve, reject) => {
        settle = (error) => (error === null ? resolve() : reject(error));
      });
      closed.catch(() => {});
      const reader = {
        closed,
        _settle: settle,
        read: () => stream._read(),
        cancel: (reason) => stream.cancel(reason),
        releaseLock() {
          if (stream._reader === reader) stream._reader = null;
        },
      };
      this._reader = reader;
      if (this._state === "closed") settle(null);
      else if (this._state === "errored") settle(this._error);
      return reader;
    }
    async *[Symbol.asyncIterator]() {
      const reader = this.getReader();
      try {
        for (;;) {
          const { value, done } = await reader.read();
          if (done) return;
          yield value;
        }
      } finally {
        reader.releaseLock();
      }
    }
  }
  g.ReadableStream ??= ReadableStream;
