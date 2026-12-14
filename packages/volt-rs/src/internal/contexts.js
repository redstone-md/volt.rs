// React contexts of the router and the handle the mounted app registers for code outside components.
import { createContext } from "react";

export const RouterContext = createContext(null);

/** Segments below the nearest layout, for `useSelectedLayoutSegment(s)`. */
export const LayoutSegmentContext = createContext(null);

/** With `[build] rsc = true`: what renders where a Server Component layout or template puts its `children`. */
export const OutletContext = createContext(null);

/** Registers `useServerInsertedHTML` callbacks; only provided while rendering on the server. */
export const ServerInsertedHTMLContext = createContext(null);

export const controller = { router: null, state: null, revalidate: null };

/** Router of the mounted app, for use outside React components. */
export function getRouter() {
  return controller.router;
}

/** Page state of the mounted app, for the `volt-rs/router` singleton. */
export function getRouterState() {
  return controller.state;
}

/**
 * Applies a server revalidation hint: drops cached route data for matching paths and, unless
 * `refresh` is false, re-runs the current route's loader when it matches. Resolves to whether it refreshed.
 */
export async function revalidatePaths(paths, options) {
  return controller.revalidate ? controller.revalidate(paths, options) : false;
}
