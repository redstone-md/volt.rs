// The React tree of a view: layouts, boundaries, templates and parallel route slots around the page.
import { Component, Fragment, Suspense, createElement as h, useContext, useMemo, use } from "react";
import { LayoutSegmentContext, RouterContext } from "./contexts.js";
import { ACCESS_FIELDS, accessStatus, isNotFound, readRedirect } from "./errors.js";
import { kindOf } from "./match.js";
import { LocaleAlternates, Metadata, resolveMetadata } from "./metadata.js";
import { ERROR_ROUTE, NOT_FOUND_ROUTE, pagesRouter, toProps } from "./pages.js";

const NEVER = new Promise(() => {});

/** Stands in for a page whose data and chunk are loading, so its nearest `loading` boundary shows. */
function Pending() {
  return use(NEVER);
}
export const PENDING_PAGE = { default: Pending };

const thenable = (value) => Object.assign(Promise.resolve(value), value);
const component = (module) => module?.default ?? module;

export function pageProps(state) {
  return { data: state.data, params: thenable(state.params ?? {}), searchParams: thenable(state.searchParams ?? {}) };
}

async function loadRoute(routes, id) {
  const entry = routes[id] ?? routes[NOT_FOUND_ROUTE];
  const module = typeof entry === "function" ? await entry() : entry;
  return module.default ?? module;
}

/** Loads route modules and resolves metadata for a page state. */
export async function createView(routes, state) {
  const route = await loadRoute(routes, state.route);
  const resolve = kindOf(route) === "app" && !state.globalError;
  const metadata = resolve ? await resolveMetadata(route, pageProps(state), state.site, state) : null;
  return { route, state, metadata };
}

/**
 * Catches errors until `resetKey` changes. Boundaries are reset this way rather than remounted with a `key`,
 * which would also remount the layouts nested inside them on every navigation.
 */
class Boundary extends Component {
  constructor(props) {
    super(props);
    this.state = { error: null, key: props.resetKey };
  }
  static getDerivedStateFromError(error) {
    return { error };
  }
  static getDerivedStateFromProps(props, state) {
    return props.resetKey === state.key ? null : { error: null, key: props.resetKey };
  }
}

class ErrorBoundary extends Boundary {
  render() {
    const { error } = this.state;
    if (!error) return this.props.children;
    if (accessStatus(error) !== null || readRedirect(error)) throw error;
    return h(this.props.fallback, { error, reset: () => this.setState({ error: null }) });
  }
}

/** Renders a segment's `not-found`, `forbidden` or `unauthorized` file for the matching status. */
class AccessBoundary extends Boundary {
  render() {
    const { error } = this.state;
    // `forced`: the server already resolved the error to this boundary.
    if (this.props.forced) return h(this.props.fallback);
    if (!error) return this.props.children;
    if (accessStatus(error) !== this.props.status) throw error;
    return h(this.props.fallback);
  }
}

/** The segment whose access fallback the server rendered: `{ status, index }`, else `null`. */
function accessOf(state) {
  if (state.access) return state.access;
  return state.notFound == null ? null : { status: 404, index: state.notFound };
}

export class RootBoundary extends Component {
  constructor(props) {
    super(props);
    this.state = { error: null };
  }
  static getDerivedStateFromError(error) {
    return { error };
  }
  componentDidCatch(error) {
    const redirect = readRedirect(error);
    if (redirect) this.props.onRedirect(redirect);
    else if (isNotFound(error)) this.props.onNotFound();
    // Under `volt dev` the error shows in the overlay and the boundary stays mounted, so Fast Refresh can
    // render the fixed tree again; rethrown, it would unmount the root.
    else if (process.env.NODE_ENV === "production" || !window.__VOLT_REFRESH__) throw error;
  }
  componentDidUpdate(previous) {
    if (previous.view !== this.props.view && this.state.error) this.setState({ error: null });
  }
  render() {
    return this.state.error ? null : this.props.children;
  }
}

/** `global-error.tsx` around the root layout: it replaces the whole document until the next navigation. */
class GlobalErrorBoundary extends Boundary {
  render() {
    const { error } = this.state;
    if (!error) return this.props.children;
    if (accessStatus(error) !== null || readRedirect(error)) throw error;
    return h(this.props.fallback, { error, reset: () => this.setState({ error: null }) });
  }
}

function dynamicName(name) {
  return (/^\[\[?\.\.\.(.+?)\]?\]$/.exec(name) ?? /^\[(.+)\]$/.exec(name))?.[1];
}

/** The route's directories below `depth`, dynamic ones replaced by their values, as in Next.js. */
function segmentsBelow(route, depth, params) {
  const out = [];
  for (const name of (route.path ?? []).slice(depth)) {
    const param = dynamicName(name);
    const value = param === undefined ? name : [].concat(params?.[param] ?? []).join("/");
    if (value !== "") out.push(value);
  }
  return out;
}

/** Pages Router tree: `_app` wrapping the page component. */
function PagesTree({ view }) {
  const { route, state } = view;
  const { router: base } = useContext(RouterContext);
  const router = useMemo(() => pagesRouter(base, state), [base, state]);
  const props = useMemo(
    () => (state.route === ERROR_ROUTE ? { statusCode: state.status, error: state.error } : toProps(state.data)),
    [state],
  );
  const app = h(component(route.app), { Component: component(route.page), pageProps: props, router });
  return h(Fragment, null, h(LocaleAlternates, { state }), app);
}

export function Tree({ view }) {
  return kindOf(view.route) === "pages" ? h(PagesTree, { view }) : h(AppTree, { view });
}

function AppTree({ view }) {
  const { route, state, metadata } = view;
  const Page = component(route.page);
  const GlobalError = route.globalError && component(route.globalError);
  const props = useMemo(() => pageProps(state), [state]);
  if (state.globalError && GlobalError) return h(GlobalError, { error: state.error, reset: () => location.reload() });
  const node = state.route === ERROR_ROUTE ? h(Page, { error: state.error, reset: () => location.reload() }) : h(Page, props);
  const tree = wrap(route.segments, node, {
    state,
    params: props.params,
    values: state.params,
    path: route.path,
    resetKey: view.key ?? state.pathname,
    access: accessOf(state),
    metadata,
  });
  return GlobalError ? h(GlobalErrorBoundary, { resetKey: view, fallback: GlobalError }, tree) : tree;
}

/**
 * Wraps a page in the boundaries and layouts of its segments, innermost first. Layouts receive their parallel
 * route slots as props next to `children`. Boundaries reset when `resetKey` changes; `path` and `values` (the
 * page's directories and raw params) key templates and the subtrees below layouts.
 */
function wrap(segments, node, { state, params, values, path, resetKey, access, metadata }) {
  // Depth of the next layout down (or of the page), whose subtree is keyed by the segments in between.
  let inner = path?.length ?? 0;
  for (let i = segments.length - 1; i >= 0; i--) {
    const segment = segments[i];
    const depth = segment.path?.length ?? 0;
    const below = segmentsBelow({ path }, depth, values);
    for (const [status, field] of Object.entries(ACCESS_FIELDS)) {
      if (!segment[field]) continue;
      const forced = access?.index === i && access.status === Number(status);
      node = h(AccessBoundary, { resetKey, status: Number(status), fallback: component(segment[field]), forced }, node);
    }
    if (segment.loading) node = h(Suspense, { fallback: h(component(segment.loading)) }, node);
    if (segment.error) node = h(ErrorBoundary, { resetKey, fallback: component(segment.error) }, node);
    // As in Next.js, a template remounts when the segment right below it changes.
    if (segment.template) node = h(component(segment.template), { key: below[0] ?? "" }, node);
    if (i === 0 && metadata !== undefined) node = h(Fragment, null, h(Metadata, { metadata }), node);
    if (segment.layout) {
      // As in Next.js, the subtree below a layout remounts when one of its segments changes (`/items/1` to
      // `/items/2`), while the layout itself stays mounted.
      const key = segmentsBelow({ path: (path ?? []).slice(0, inner) }, depth, values).join("/");
      node = h(Fragment, { key }, node);
      const layout = h(component(segment.layout), { params, ...slotProps(segment, state, params) }, node);
      node = h(LayoutSegmentContext.Provider, { value: below }, layout);
      inner = depth;
    }
  }
  return node;
}

function slotProps(segment, state, params) {
  if (!segment.slots) return null;
  const props = {};
  for (const [name, slot] of Object.entries(segment.slots)) props[name] = slotNode(slot, state, params);
  return props;
}

/** The matched page of a slot, else its `default` page, else nothing. */
function slotNode(slot, state, params) {
  const own = state.slots?.[slot.key];
  const route = own?.route ? slot.routes[own.route] : null;
  if (!route) return slot.default ? h(component(slot.default), { params }) : null;
  const props = { data: own.data, params: thenable(own.params ?? {}), searchParams: thenable(state.searchParams ?? {}) };
  const key = `${own.route}:${JSON.stringify(own.params ?? {})}`;
  const failed = own.error ? failure(route.segments, own.error) : null;
  const options = { state, params: props.params, values: own.params, resetKey: key };
  const node = failed
    ? wrap(route.segments.slice(0, failed.depth + 1), failed.node, options)
    : wrap(route.segments, h(component(route.page), props), options);
  return h(SlotScope, { params: own.params, data: own.data }, node);
}

/**
 * The innermost `not-found` or `error` file of a slot page whose loader failed, rendered in place of the page.
 * The server only reports failures that such a file catches.
 */
function failure(segments, error) {
  const field = error.notFound ? "notFound" : "error";
  for (let depth = segments.length - 1; depth >= 0; depth--) {
    const module = segments[depth][field];
    if (!module) continue;
    const props = error.notFound ? {} : { error, reset: () => location.reload() };
    return { depth, node: h(component(module), props) };
  }
  return null;
}

/** Inside a slot, `useParams` adds the slot page's params to the page's and `useData` reads the slot's data. */
function SlotScope({ params, data, children }) {
  const context = useContext(RouterContext);
  const value = useMemo(
    () => context && { ...context, state: { ...context.state, params: { ...context.state.params, ...params }, data } },
    [context, params, data],
  );
  return h(RouterContext.Provider, { value }, children);
}
