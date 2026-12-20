// Browser history and URLs of client navigations.
import { useEffect } from "react";
import { DEFAULT_LOCALE, endpoint, localizeHref, splitLocale, stripBase, withBase } from "./config.js";
import { controller } from "./contexts.js";
import { routerEvents } from "./events.js";
import { kindOf, matchPath } from "./match.js";

/**
 * Applies a client navigation result for the app URL `page` on top of the view it starts from: slots without a
 * match keep what they showed, and a `retain` result (an interception or a URL that only exists in slots) keeps
 * the page as well.
 */
export function settle(next, base, page) {
  const slots = { ...next.state.slots };
  for (const [key, own] of Object.entries(slots)) {
    const before = base.state.slots?.[key];
    if (own.route === null && before?.route) slots[key] = before;
  }
  if (!next.state.retain) return { ...next, state: { ...next.state, slots }, page };
  const { pathname, search, searchParams } = next.state;
  const state = { ...base.state, pathname, search, searchParams, slots: { ...base.state.slots, ...slots } };
  return { ...base, state, key: base.key ?? base.state.pathname, page: pageOf(base) };
}

/** The app URL of the page a view shows, which differs from the location while slots are retained. */
export const pageOf = (view) => view.page ?? `${view.state.pathname}${view.state.search ?? ""}`;

/**
 * History state of an entry. `from` and `page` restore an intercepted view on back and forward after a reload,
 * when the in-memory view of the entry is gone.
 */
export const entryState = (key, from, view) => ({ __volt: key, from, page: pageOf(view) });

export const historyKey = () => Math.random().toString(36).slice(2, 10);

/** Header naming the route a client navigation starts from, so the server can resolve intercepting routes. */
export const FROM_HEADER = "x-volt-from";

/** Where route data comes from: the server, or JSON files written by `volt export`. */
export function dataUrl(path, search, exported) {
  if (exported) return endpoint(`/_volt/data${path === "/" ? "/index" : path}.json`);
  return endpoint(`/_volt/data?path=${encodeURIComponent(path + search)}`);
}

/**
 * The href to load for a navigation: `locale: false` keeps it as given, a locale string switches to that
 * locale, and by default the current locale is kept.
 */
export function localize(href, locale, current) {
  if (locale === false || typeof href !== "string") return href;
  return typeof locale === "string" ? localizeHref(href, locale, true) : localizeHref(href, current);
}

/** Route path of an app path, without its locale prefix. */
export const routePath = (path) => splitLocale(path).path;

/**
 * Whether a revalidation hint covers an app path. A prefixed hint (`/de/about`) covers only that
 * locale; an unprefixed one covers every locale.
 */
export function hints(hint, pathname) {
  if (hint === "*") return true;
  const want = splitLocale(hint);
  const page = splitLocale(pathname);
  return (!want.locale || want.locale === (page.locale ?? DEFAULT_LOCALE)) && matchPath(want.path, page.path);
}

/** Resolves an app href to a URL and its app path (`null` when it is not part of this app). */
export function locate(href) {
  const url = new URL(withBase(href), location.href);
  return { url, path: url.origin === location.origin ? stripBase(url.pathname) : null };
}

export function saveScroll(key) {
  try {
    sessionStorage.setItem(`volt:scroll:${key}`, String(window.scrollY));
  } catch {}
}

export function readScroll(key) {
  try {
    return Number(sessionStorage.getItem(`volt:scroll:${key}`)) || 0;
  } catch {
    return 0;
  }
}

export const pathOf = (url) => url.pathname + url.search + url.hash;

export function searchParams(search) {
  const out = {};
  for (const [key, value] of new URLSearchParams(search)) {
    out[key] = Object.hasOwn(out, key) ? [].concat(out[key], value) : value;
  }
  return out;
}

/**
 * Registers the mounted router for code outside components and handles Back and Forward: each history entry
 * restores the view it showed, or loads it again. `refs` are the navigation refs of `App`.
 */
export function useHistorySync({ router, revalidate, load, commit, cancel, begin, buildId }, refs) {
  const { current, entries, beforePop, ticket, inflight } = refs;
  useEffect(() => {
    controller.router = router;
    controller.state = current.current.state;
    routerEvents.emit("ready");
    controller.revalidate = revalidate;
    history.scrollRestoration = "manual";
    // A document load shows the page itself, whatever the entry showed before a reload.
    const initialKey = history.state?.__volt ?? historyKey();
    history.replaceState({ __volt: initialKey }, "", location.href);
    if (!entries.current.has(initialKey)) entries.current.set(initialKey, { from: null, view: current.current });
    // The page under an intercepted view whose entry was created before a reload.
    const restore = async (page) => {
      if (!page) return null;
      const [path, query] = page.split(/\?(.*)/s);
      const view = await load(path, query ? `?${query}` : "", false, null);
      return view.redirect || view.state.retain ? null : view;
    };
    const onPopState = async (event) => {
      const key = event.state?.__volt;
      if (!key) return;
      // Back from an entry the app pushed itself (`history.pushState` to open a modal, say) lands on the entry
      // still shown: nothing was navigated, so the page keeps its data and scroll position.
      if (entries.current.get(key)?.view === current.current) {
        cancel();
        return;
      }
      const as = pathOf(location);
      if (beforePop.current && beforePop.current({ url: as, as, options: {} }) === false) {
        cancel();
        return;
      }
      const change = { as, shallow: false };
      const own = begin(change);
      try {
        const path = stripBase(location.pathname);
        if (path === null) return location.reload();
        const entry = entries.current.get(key);
        const from = entry ? entry.from : event.state.from;
        const next = await load(path, location.search, false, from);
        if (own !== ticket.current) return;
        inflight.current = null;
        if (next.redirect || next.state.buildId !== buildId) return location.reload();
        const base = entry?.view ?? (next.state.retain ? await restore(event.state.page) : current.current);
        if (own !== ticket.current) return;
        if (!base) return location.reload();
        const view = settle(next, base, path + location.search);
        if (kindOf(view.route) !== kindOf(current.current.route)) return location.reload();
        entries.current.set(key, { from: from ?? null, view });
        commit(view, { top: readScroll(key) }, change);
      } catch (error) {
        if (own !== ticket.current) return;
        inflight.current = null;
        routerEvents.emit("routeChangeError", error, as, { shallow: false });
        location.reload();
      }
    };
    addEventListener("popstate", onPopState);
    return () => removeEventListener("popstate", onPopState);
  }, [router, revalidate, load, commit, cancel, begin, buildId, current, entries, beforePop, ticket, inflight]);
}
