import { createElement as h, useCallback, useEffect, useMemo, useRef, useState, useTransition } from "react";
import { rememberLocale, stripBase } from "./config.js";
import { RouterContext, controller } from "./contexts.js";
import { routerEvents } from "./events.js";
import {
  entryState,
  hints,
  historyKey,
  localize,
  locate,
  pathOf,
  routePath,
  saveScroll,
  searchParams,
  settle,
  useHistorySync,
} from "./history.js";
import { findRoute, isPagesView, kindOf } from "./match.js";
import { ERROR_ROUTE, NOT_FOUND_ROUTE } from "./pages.js";
import { useRouteData } from "./route-data.js";
import { RootBoundary } from "./boundaries.js";
import { Tree, createView } from "./tree.js";

export { ERROR_ROUTE, NOT_FOUND_ROUTE };
export {
  LayoutSegmentContext,
  RouterContext,
  ServerInsertedHTMLContext,
  getRouter,
  getRouterState,
  revalidatePaths,
} from "./contexts.js";
export { localize } from "./history.js";
export { isPagesView, matchPath, matchRoute } from "./match.js";
export { createView, pageProps } from "./tree.js";


/**
 * Root component: owns the current view and performs client-side navigation. `shells` holds, for routes
 * with `loading` UI, lazy modules of their segments without the page, shown while a navigation loads.
 */
export function App({ routes, shells = {}, initial }) {
  const [view, setView] = useState(initial);
  const [pending, startTransition] = useTransition();
  const scroll = useRef(null);
  const current = useRef(view);
  const completing = useRef(null);
  const ticket = useRef(0);
  const inflight = useRef(null);
  const beforePop = useRef(null);
  // Per history entry: the route its navigation started from and the view it showed, so back and forward
  // resolve intercepting routes and unmatched slots as they were.
  const entries = useRef(new Map());
  const buildId = initial.state.buildId;
  current.current = view;
  const exported = initial.state.export === true;

  const { cache, load, preview } = useRouteData(routes, shells, exported, current);

  /**
   * Cancels the navigation still loading, if any, and returns a new ticket. A cancelled navigation must
   * not commit its view or touch history once another one, a Back or Forward included, has begun.
   */
  const cancel = useCallback(() => {
    if (inflight.current) {
      const cancelled = Object.assign(new Error("Route Cancelled"), { cancelled: true });
      routerEvents.emit("routeChangeError", cancelled, inflight.current.as, { shallow: inflight.current.shallow });
      inflight.current = null;
    }
    return ++ticket.current;
  }, []);

  /** Starts a navigation and returns its ticket. */
  const begin = useCallback(
    (event) => {
      const own = cancel();
      inflight.current = event;
      routerEvents.emit("routeChangeStart", event.as, { shallow: event.shallow });
      return own;
    },
    [cancel],
  );

  const commit = useCallback((next, after, event) => {
    startTransition(() => {
      scroll.current = after;
      completing.current = event;
      setView(next);
    });
  }, []);

  const navigate = useCallback(
    async (href, { replace = false, scroll: toTop = true, fresh = false, shallow = false, locale } = {}) => {
      if (typeof locale === "string") rememberLocale(locale);
      const { url, path } = locate(localize(href, locale, current.current.state.locale));
      if (path === null) {
        location.href = url.href;
        return;
      }
      const as = pathOf(url);
      const event = { as, shallow };
      const own = begin(event);
      if (fresh) cache.current.clear();
      saveScroll(history.state?.__volt);
      const key = replace ? (history.state?.__volt ?? historyKey()) : historyKey();
      const target = toTop ? { top: 0 } : null;
      if (shallow && url.pathname === location.pathname) {
        inflight.current = null;
        routerEvents.emit("beforeHistoryChange", as, { shallow });
        const from = entries.current.get(history.state?.__volt)?.from ?? null;
        history[replace ? "replaceState" : "pushState"]({ ...history.state, __volt: key }, "", url.href);
        const state = { ...current.current.state, search: url.search, searchParams: searchParams(url.search) };
        const view = { ...current.current, state };
        entries.current.set(key, { from, view });
        commit(view, url.hash ? { hash: url.hash.slice(1) } : target, event);
        return;
      }
      const base = current.current;
      const from = base.state.route;
      let entered = false;
      // The loading preview enters the history entry early; the final view then completes its state.
      const enter = (state) => {
        if (entered) return history.replaceState(state, "", url.href);
        entered = true;
        routerEvents.emit("beforeHistoryChange", as, { shallow });
        history[replace ? "replaceState" : "pushState"](state, "", url.href);
      };
      const request = load(path, url.search, fresh, from);
      let settled = false;
      let previewed = false;
      request.then(
        () => (settled = true),
        () => (settled = true),
      );
      // An urgent update, not a transition, so the target's `loading` boundary shows instead of the old page.
      if (!isPagesView(base)) {
        preview(path, url.search).then(
          (view) => {
            if (!view || settled || own !== ticket.current) return;
            previewed = true;
            enter({ __volt: key, from });
            scroll.current = url.hash ? null : target;
            completing.current = null;
            setView(view);
          },
          () => {},
        );
      }
      let next;
      try {
        next = await request;
      } catch (error) {
        if (own !== ticket.current) return;
        inflight.current = null;
        routerEvents.emit("routeChangeError", error, as, { shallow });
        location.href = url.href;
        return;
      }
      if (own !== ticket.current) return;
      inflight.current = null;
      if (next.redirect) return navigate(next.redirect, { replace: true, scroll: toTop, locale: false });
      const view = settle(next, base, path + url.search);
      if (next.state.buildId !== buildId || kindOf(view.route) !== kindOf(base.route)) {
        location.href = url.href;
        return;
      }
      enter(entryState(key, from, view));
      entries.current.set(key, { from, view });
      commit(view, url.hash ? { hash: url.hash.slice(1) } : previewed ? null : target, event);
    },
    [load, commit, preview, begin, buildId],
  );

  const revalidate = useCallback(
    async (paths, { refresh = true } = {}) => {
      const hit = (pathname) => paths.some((path) => hints(path, pathname));
      for (const key of [...cache.current.keys()]) if (hit(key.split(/[? ]/)[0])) cache.current.delete(key);
      const current = stripBase(location.pathname);
      if (!refresh || current === null || !hit(current)) return false;
      await navigate(`${current}${location.search}${location.hash}`, { replace: true, scroll: false, fresh: true, locale: false });
      return true;
    },
    [navigate],
  );

  const router = useMemo(
    () => ({
      push: (href, options) => navigate(href, options),
      replace: (href, options) => navigate(href, { ...options, replace: true }),
      refresh: () =>
        navigate(`${stripBase(location.pathname) ?? "/"}${location.search}${location.hash}`, {
          replace: true,
          scroll: false,
          fresh: true,
          locale: false,
        }),
      back: () => history.back(),
      forward: () => history.forward(),
      prefetch: (href, { locale } = {}) => {
        const { url, path } = locate(localize(href, locale, current.current.state.locale));
        if (path === null) return;
        load(path, url.search, false, current.current.state.route).catch(() => {});
        const match = findRoute(Object.keys(routes), routePath(path));
        if (match && shells[match.id]) shells[match.id]().catch(() => {});
      },
      beforePopState: (callback) => {
        beforePop.current = callback;
      },
    }),
    [navigate, load, routes, shells],
  );

  useHistorySync({ router, revalidate, load, commit, cancel, begin, buildId }, { current, entries, beforePop, ticket, inflight });

  useEffect(() => {
    controller.state = view.state;
    const target = scroll.current;
    scroll.current = null;
    const event = completing.current;
    completing.current = null;
    if (target?.hash) document.getElementById(target.hash)?.scrollIntoView();
    else if (target) window.scrollTo(0, target.top);
    if (event) routerEvents.emit("routeChangeComplete", event.as, { shallow: event.shallow });
  }, [view]);

  const showNotFound = useCallback(async () => {
    const next = await createView(routes, { ...view.state, route: NOT_FOUND_ROUTE, status: 404 });
    const key = history.state?.__volt;
    if (key) entries.current.set(key, { from: entries.current.get(key)?.from ?? null, view: next });
    commit(next, null, null);
  }, [routes, view, commit]);

  const value = useMemo(() => ({ router, pending, state: view.state }), [router, pending, view.state]);
  return h(
    RouterContext.Provider,
    { value },
    h(RootBoundary, { view, onRedirect: (r) => navigate(r.location, { replace: r.type === "replace" }), onNotFound: showNotFound }, h(Tree, { view })),
  );
}