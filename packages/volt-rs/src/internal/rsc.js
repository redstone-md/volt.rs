// The Server Components bundle of `[build] rsc = true`, built with the `react-server` condition and evaluated
// before the server bundle: it renders App Router pages to Flight payloads. `'use client'` modules reach it as
// client references, which the payload names by module id.
import { createElement as h } from "react";
import { renderToReadableStream } from "react-server-dom-webpack/server.edge";
import { ErrorPage } from "./defaults.js";
import { ErrorPage as ClientErrorPage } from "./defaults-client.js";
import { ACCESS_FIELDS } from "./errors.js";
import { resolveMetadata } from "./metadata.js";
import { Outlet } from "./outlet.js";
import { ERROR_ROUTE } from "./pages.js";

const CLIENT_REFERENCE = Symbol.for("react.client.reference");

/** Every reference `id#name` names its module, loaded in the browser as the chunk of the same id. */
const manifest = new Proxy(
  {},
  {
    get(_, key) {
      const [id, name] = String(key).split("#");
      return { id, chunks: [id, id], name };
    },
  },
);

const component = (module) => module?.default ?? module;
const thenable = (value) => Object.assign(Promise.resolve(value), value);

/** A component the payload passes as a value, which must be a Client Component: `error` and `global-error`. */
function clientComponent(module, file) {
  const value = component(module);
  if (value === ErrorPage) return ClientErrorPage;
  if (value?.$$typeof === CLIENT_REFERENCE) return value;
  throw new Error(`${file} files must be Client Components: add "use client" at the top of the file`);
}

/**
 * The page of each parallel route slot, or its `default` page. Slot layouts and boundaries are not rendered
 * yet with Server Components.
 */
function slots(segment, state, params) {
  if (!segment.slots) return null;
  const props = {};
  for (const [name, slot] of Object.entries(segment.slots)) {
    const own = state.slots?.[slot.key];
    const route = own?.route ? slot.routes[own.route] : null;
    const page = { data: own?.data, params: thenable(own?.params ?? {}), searchParams: thenable(state.searchParams ?? {}) };
    props[name] = route
      ? h(component(route.page), page)
      : slot.default
        ? h(component(slot.default), { params })
        : null;
  }
  return props;
}

/**
 * The payload of a page: its metadata, the page, and per segment the rendered layout, template, loading and
 * access files, with the error components. Layouts and templates get an `Outlet` as `children`, where the
 * tree puts the segment below.
 */
async function model(route, state) {
  const params = thenable(state.params ?? {});
  const props = { data: state.data, params, searchParams: thenable(state.searchParams ?? {}) };
  const metadata = state.globalError ? null : await resolveMetadata(route, props, state.site, state);
  const segments = route.segments.map((segment) => {
    const out = {};
    if (segment.layout) out.layout = h(component(segment.layout), { params, ...slots(segment, state, params) }, h(Outlet));
    if (segment.template) out.template = h(component(segment.template), null, h(Outlet));
    if (segment.loading) out.loading = h(component(segment.loading));
    if (segment.error) out.error = clientComponent(segment.error, "error");
    for (const field of Object.values(ACCESS_FIELDS)) if (segment[field]) out[field] = h(component(segment[field]));
    return out;
  });
  const page = state.route === ERROR_ROUTE ? clientComponent(route.page, "error") : h(component(route.page), props);
  const globalError = route.globalError ? clientComponent(route.globalError, "global-error") : null;
  return { metadata, segments, page, globalError };
}

async function read(stream) {
  const reader = stream.getReader();
  const decoder = new TextDecoder();
  let text = "";
  for (;;) {
    const { done, value } = await reader.read();
    if (done) return text + decoder.decode();
    text += decoder.decode(value, { stream: true });
  }
}

/** The Flight payload of an App Router page state, as text. */
async function render(route, state) {
  const stream = renderToReadableStream(await model(route, state), manifest, {
    onError(error) {
      // `notFound()`, `redirect()` and the access errors keep their digest, which the server render reads.
      if (typeof error?.digest === "string") return error.digest;
      console.error(error);
      return undefined;
    },
  });
  return read(stream);
}

/** Called by the generated Server Components entry with the App Router routes. */
export function installRsc(routes) {
  globalThis.__VOLT_RSC__ = { routes, render };
}
