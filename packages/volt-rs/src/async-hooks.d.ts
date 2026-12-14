/** `AsyncLocalStorage` from `node:async_hooks`, carried across `await`, `.then` callbacks and timers on the server. */
export declare class AsyncLocalStorage<T> {
  static bind<F extends (...args: any[]) => any>(fn: F): F;
  static snapshot(): <R, A extends unknown[]>(fn: (...args: A) => R, ...args: A) => R;
  getStore(): T | undefined;
  run<R, A extends unknown[]>(store: T, fn: (...args: A) => R, ...args: A): R;
  exit<R, A extends unknown[]>(fn: (...args: A) => R, ...args: A): R;
  enterWith(store: T): void;
  disable(): void;
}

declare const asyncHooks: { AsyncLocalStorage: typeof AsyncLocalStorage };
export default asyncHooks;
