// Route data of client navigations: fetched JSON views, cached for prefetches, and loading previews.
import { useCallback, useRef } from "react";
import { DEFAULT_LOCALE, LOCALES, splitLocale } from "./config.js";
import { FROM_HEADER, dataUrl, searchParams } from "./history.js";
import { findRoute } from "./match.js";
import { PENDING_PAGE, createView } from "./tree.js";

const PREFETCH_TTL = 30_000;

/**
 * `load` fetches the view of an app path, reusing a prefetch younger than `PREFETCH_TTL`; `preview` builds the
 * loading view of a route with `loading` UI from its shell. `current` is the ref of the view on screen.
 */
export function useRouteData(routes, shells, exported, current) {
  const cache = useRef(new Map());

  const load = useCallback(
    (path, search, fresh, from) => {
      const key = `${path}${search} ${from ?? ""}`;
      const cached = cache.current.get(key);
      if (!fresh && cached && Date.now() - cached.at < PREFETCH_TTL) return cached.promise;
      const headers = { accept: "application/json" };
      if (from) headers[FROM_HEADER] = from;
      const promise = fetch(dataUrl(path, search, exported), { headers })
        .then((response) => {
          if (!response.ok && exported) throw new Error(`no exported data for ${path}`);
          return response.json();
        })
        .then((state) => {
          if (state.redirect) return { redirect: state.redirect };
          // Middleware answered with a response of its own, which only a document load can show.
          if (state.document) throw new Error(`${path} must be loaded as a document`);
          return state.retain ? { state } : createView(routes, state);
        });
      cache.current.set(key, { promise, at: Date.now() });
      // A newer request for the same key may have replaced this one by the time it fails.
      promise.catch(() => cache.current.get(key)?.promise === promise && cache.current.delete(key));
      return promise;
    },
    [routes, exported],
  );

  /** The loading view of a route with `loading` UI: its layouts around a page that is still pending. */
  const preview = useCallback(
    async (path, search) => {
      const { locale, path: pathname } = splitLocale(path);
      const match = findRoute(Object.keys(routes), pathname);
      const shell = match && shells[match.id];
      if (!shell) return null;
      const entry = routes[match.id];
      if (typeof entry === "function") entry().catch(() => {});
      const module = await shell();
      const state = {
        ...current.current.state,
        route: match.id,
        pathname,
        locale: LOCALES.length ? (locale ?? DEFAULT_LOCALE) : current.current.state.locale,
        search,
        params: match.params,
        searchParams: searchParams(search),
        data: null,
        status: 200,
        error: undefined,
        action: undefined,
        notFound: undefined,
        globalError: undefined,
      };
      return { route: { ...(module.default ?? module), page: PENDING_PAGE }, state, metadata: current.current.metadata };
    },
    [routes, shells],
  );

  return { cache, load, preview };
}
