import { NextRequest, NextResponse } from "../server.js";
import { accessStatus, readRedirect } from "./errors.js";
import { handlerRequest, reportError } from "./instrumentation.js";
import { applyCookies, createRequest, finish, runWithRequest } from "./request.js";

const METHODS = ["GET", "HEAD", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"];

/** Methods a route module answers: its exports, `HEAD` with `GET`, and `OPTIONS` always. */
function allowed(module) {
  const own = METHODS.filter((method) => typeof module[method] === "function");
  if (own.includes("GET") && !own.includes("HEAD")) own.push("HEAD");
  if (!own.includes("OPTIONS")) own.push("OPTIONS");
  return own;
}

/**
 * Writes a `Response` to the engine sink: the head as JSON, then the body chunks as bytes. `stream` tells the
 * server whether the body is a `ReadableStream` to forward as it is written (server-sent events, AI streams) or
 * one known up front, which it sends with a length.
 */
async function send(response, sink) {
  const headers = [...response.headers];
  const stream = response._stream != null;
  if (!sink.shell(JSON.stringify({ status: response.status, headers, stream }))) return "";
  const body = response.body;
  if (!body) return "";
  const encoder = new TextEncoder();
  const reader = body.getReader();
  try {
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      const bytes = typeof value === "string" ? encoder.encode(value) : value;
      if (bytes.byteLength && !sink.write(bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes))) {
        // The client went away: let the stream's source stop producing.
        await reader.cancel();
        break;
      }
    }
  } finally {
    reader.releaseLock?.();
  }
  return "";
}

const ACCESS_TEXT = { 401: "Unauthorized", 403: "Forbidden", 404: "Not Found" };

/** `redirect()`, `notFound()`, `forbidden()` and `unauthorized()` thrown by a handler become their responses. */
function thrown(error) {
  const redirect = readRedirect(error);
  if (redirect) return new Response(null, { status: redirect.status, headers: { location: redirect.location } });
  const status = accessStatus(error);
  if (status !== null) return new Response(ACCESS_TEXT[status], { status });
  throw error;
}

/** The request of a handler or middleware call, from the JSON the server sends. */
function request(input, body) {
  const init = { method: input.method, headers: input.headers, nextConfig: { basePath: input.basePath } };
  if (input.method !== "GET" && input.method !== "HEAD" && body?.length) init.body = body;
  return new NextRequest(input.url, init);
}

/** Runs `run(input)` with the request of `input` current, for `next/headers` and `after()`. */
function withRequest(payload, run) {
  const input = JSON.parse(payload);
  const request = createRequest(input.headers, true);
  return runWithRequest(request, () => run(input, request)).finally(() => finish(request));
}

/** Runs the `route.ts` handler of `input.route` for one request. */
export const handle = (handlers, payload, sink) =>
  withRequest(payload, (input, store) => handleRoute(handlers, input, store, sink));

async function handleRoute(handlers, input, store, sink) {
  const module = handlers[input.route];
  if (!module) throw new Error(`no route handler for ${input.route}`);
  const methods = allowed(module);
  const handler = module[input.method] ?? (input.method === "HEAD" ? module.GET : undefined);
  if (!handler) {
    const status = input.method === "OPTIONS" ? 204 : 405;
    return send(new Response(null, { status, headers: { allow: methods.join(", ") } }), sink);
  }
  const params = input.params ?? {};
  // Next.js 15 passes `params` as a promise; earlier versions as an object. This serves both.
  const context = { params: Object.assign(Promise.resolve(params), params) };
  let response;
  try {
    response = await handler(request(input, sink.body), context);
  } catch (error) {
    await reportError(error, handlerRequest(input), { routerKind: "App Router", routePath: input.route, routeType: "route" });
    response = thrown(error);
  }
  if (!(response instanceof Response)) {
    throw new TypeError(`${input.method} ${input.route} did not return a Response`);
  }
  return send(applyCookies(store, response), sink);
}

/** Runs `middleware.ts` for one request; a matcher JavaScript must evaluate is tested first. */
export const middleware = (module, payload, sink) =>
  withRequest(payload, (input, store) => runMiddleware(module, input, store, sink));

async function runMiddleware(module, input, store, sink) {
  if (input.matchers?.length && !input.matchers.some((source) => new RegExp(source).test(input.path))) {
    return send(NextResponse.next(), sink);
  }
  const run = module.middleware ?? module.proxy ?? module.default;
  if (typeof run !== "function") throw new Error("middleware.ts must export a `middleware` function");
  let response;
  try {
    response = await run(request(input, sink.body), { waitUntil() {} });
  } catch (error) {
    await reportError(error, handlerRequest(input), { routerKind: "App Router", routePath: "/proxy", routeType: "proxy" });
    response = thrown(error);
  }
  return send(applyCookies(store, response instanceof Response ? response : NextResponse.next()), sink);
}

/** Route segment config of every handler, read by `volt build`. */
/**
 * A metadata image script (`opengraph-image.tsx`, `icon.tsx`, ...) as a route handler: its default export
 * answers `GET` with `{ params }`, a promise that also holds the values, as in Next.js.
 */
export function imageRoute(module) {
  return {
    GET: (request, context) => module.default({ params: context.params }),
    dynamic: module.dynamic,
    revalidate: module.revalidate,
  };
}

export function configs(handlers) {
  return Object.entries(handlers).map(([id, module]) => ({
    id,
    methods: allowed(module),
    dynamic: typeof module.dynamic === "string" ? module.dynamic : "auto",
    revalidate: typeof module.revalidate === "number" ? module.revalidate : null,
  }));
}
