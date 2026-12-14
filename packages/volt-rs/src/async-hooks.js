// `node:async_hooks` on the server: `AsyncLocalStorage` backed by volt's async context.
import { bind, enter, read, runIn, snapshot, withStore } from "./internal/context.js";

export class AsyncLocalStorage {
  /** `fn` bound to the context running now. */
  static bind(fn) {
    return bind(fn);
  }

  /** A function that runs its callback in the context running now. */
  static snapshot() {
    const frame = snapshot();
    return (fn, ...args) => runIn(frame, fn, undefined, args);
  }

  getStore() {
    return read(this);
  }

  run(store, fn, ...args) {
    return runIn(withStore(this, store), fn, undefined, args);
  }

  exit(fn, ...args) {
    return runIn(withStore(this, undefined), fn, undefined, args);
  }

  enterWith(store) {
    enter(withStore(this, store));
  }

  disable() {
    enter(withStore(this, undefined));
  }
}

export default { AsyncLocalStorage };
