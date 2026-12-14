// `next/headers`: the incoming request's headers and cookies on the server.
import { useRequest } from "./internal/request.js";

/** The request headers, read-only. Reading them renders the page for every request. */
export async function headers() {
  return useRequest("headers()").headers;
}

/**
 * The request cookies. In route handlers and middleware, `set()` and `delete()` add `Set-Cookie` headers to the
 * response; while rendering they throw, as in Next.js.
 */
export async function cookies() {
  const request = useRequest("cookies()");
  return {
    get size() {
      return request.cookies.size;
    },
    get: (name) => request.cookies.get(name),
    getAll: (name) => request.cookies.getAll(name),
    has: (name) => request.cookies.has(name),
    toString: () => request.cookies.toString(),
    [Symbol.iterator]: () => request.cookies[Symbol.iterator](),
    set(...args) {
      writable(request);
      request.setCookies.set(...args);
      const cookie = request.setCookies.get(typeof args[0] === "object" ? args[0].name : args[0]);
      request.cookies.set(cookie.name, cookie.value);
      return this;
    },
    delete(name) {
      writable(request);
      request.setCookies.delete(name);
      request.cookies.delete(typeof name === "object" ? name.name : name);
      return this;
    },
  };
}

function writable(request) {
  if (!request.mutable) {
    throw new TypeError("Cookies can only be modified in a Server Action or Route Handler, not while rendering");
  }
}
