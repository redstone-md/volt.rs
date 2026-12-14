export interface RequestCookie {
  name: string;
  value: string;
}

export interface CookieOptions {
  domain?: string;
  path?: string;
  expires?: Date | number;
  maxAge?: number;
  httpOnly?: boolean;
  secure?: boolean;
  sameSite?: boolean | "lax" | "strict" | "none";
  partitioned?: boolean;
  priority?: "low" | "medium" | "high";
}

export interface ReadonlyRequestCookies {
  readonly size: number;
  get(name: string | { name: string }): RequestCookie | undefined;
  getAll(name?: string | { name: string }): RequestCookie[];
  has(name: string): boolean;
  /** Route handlers and middleware only: adds a `Set-Cookie` header to the response. */
  set(name: string, value: string, options?: CookieOptions): this;
  set(cookie: RequestCookie & CookieOptions): this;
  /** Route handlers and middleware only. */
  delete(name: string | ({ name: string } & CookieOptions)): this;
  toString(): string;
  [Symbol.iterator](): IterableIterator<[string, RequestCookie]>;
}

/** The request headers, read-only. Reading them renders the page for every request. */
export function headers(): Promise<Headers>;
/** The request cookies; reading them renders the page for every request. */
export function cookies(): Promise<ReadonlyRequestCookies>;
