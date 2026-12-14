import { useContext, useMemo } from "react";
import { DEFAULT_LOCALE, LOCALES } from "./internal/config.js";
import { LayoutSegmentContext, RouterContext, ServerInsertedHTMLContext, getRouter } from "./internal/router.js";

export { forbidden, notFound, permanentRedirect, redirect, unauthorized } from "./internal/errors.js";
export { getRouter };

function useRouterContext() {
  const context = useContext(RouterContext);
  if (!context) throw new Error("volt-rs: navigation hooks must be used inside the app tree");
  return context;
}

export function useRouter() {
  return useRouterContext().router;
}

export function usePathname() {
  return useRouterContext().state.pathname;
}

export function useSearchParams() {
  const { search } = useRouterContext().state;
  return useMemo(() => new URLSearchParams(search), [search]);
}

export function useParams() {
  return useRouterContext().state.params;
}

/** Data returned by the route's Rust loader. */
export function useData() {
  return useRouterContext().state.data;
}

/** True while a client-side navigation is in flight. */
export function useNavigationPending() {
  return useRouterContext().pending;
}

/**
 * Active segments below the layout this is called from (`["blog", "hello"]` in the root layout on
 * `/blog/hello`). Parallel route slots are not supported, so any key other than `children` returns `[]`.
 */
export function useSelectedLayoutSegments(parallelRoutesKey = "children") {
  const segments = useContext(LayoutSegmentContext);
  return parallelRoutesKey === "children" ? (segments ?? []) : [];
}

/** The active segment one level below the layout this is called from, or `null` at the page itself. */
export function useSelectedLayoutSegment(parallelRoutesKey = "children") {
  return useSelectedLayoutSegments(parallelRoutesKey)[0] ?? null;
}

/**
 * Adds the returned elements to the head of the server-rendered document once the whole tree has rendered,
 * which CSS-in-JS libraries use to flush their styles. Does nothing in the browser.
 */
export function useServerInsertedHTML(callback) {
  const register = useContext(ServerInsertedHTMLContext);
  if (register) register(callback);
}

/** Renders the page for every request instead of caching or prerendering it, like `connection()`. */
export function unstable_noStore() {
  globalThis.__volt_connection?.();
}

/**
 * Renders the page for every request instead of caching or prerendering it. Its request store lives in the
 * server runtime, which this module, also loaded in the browser, does not import.
 */
export async function connection() {
  globalThis.__volt_connection?.();
}

/** Active locale: the `[i18n]` locale of the URL, else the default locale, else `[site] language`. */
export function useLocale() {
  return useRouterContext().state.locale ?? DEFAULT_LOCALE;
}

/** The active locale with the `[i18n]` locales (empty when internationalized routing is off). */
export function useI18n() {
  const locale = useLocale();
  return useMemo(() => ({ locale, locales: LOCALES, defaultLocale: DEFAULT_LOCALE }), [locale]);
}
