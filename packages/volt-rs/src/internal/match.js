// Route patterns: matching app paths against them and ranking matches like the server router.
export const kindOf = (route) => route.kind ?? "app";

/** Whether a view renders a Pages Router page. */
export const isPagesView = (view) => kindOf(view.route) === "pages";

const isDynamic = (segment) => segment.startsWith("[");
const isGroup = (segment) => segment.startsWith("(") && segment.endsWith(")");

function decodeSegment(segment) {
  try {
    return decodeURIComponent(segment);
  } catch {
    return segment;
  }
}

const patternSegments = (pattern) => pattern.split("?")[0].split("/").filter((s) => s && !isGroup(s));

/** Params of `pathname` under a route pattern (`/blog/[slug]`, `/docs/[...rest]`, `/[[...all]]`), or `null`. */
export function matchRoute(pattern, pathname) {
  const want = patternSegments(pattern);
  const have = pathname.split("/").filter(Boolean).map(decodeSegment);
  const params = {};
  for (let i = 0; i < want.length; i++) {
    const segment = want[i];
    if (segment.startsWith("[[...")) {
      if (have.length > i) params[segment.slice(5, -2)] = have.slice(i);
      return params;
    }
    if (segment.startsWith("[...")) {
      if (have.length <= i) return null;
      params[segment.slice(4, -1)] = have.slice(i);
      return params;
    }
    if (i >= have.length) return null;
    if (isDynamic(segment)) params[segment.slice(1, -1)] = have[i];
    else if (decodeSegment(segment) !== have[i]) return null;
  }
  return want.length === have.length ? params : null;
}

/** Matches a pathname against a path or route pattern. */
export function matchPath(pattern, pathname) {
  return matchRoute(pattern, pathname) !== null;
}

const specificity = (segment) => (segment.startsWith("[[...") ? 0 : segment.startsWith("[...") ? 1 : isDynamic(segment) ? 2 : 3);

/** The page route serving `pathname`, ranked like the server router: static, then dynamic, then catch-all segments. */
export function findRoute(ids, pathname) {
  let best = null;
  for (const id of ids) {
    if (id.startsWith("/_")) continue;
    const params = matchRoute(id, pathname);
    if (!params) continue;
    const ranks = patternSegments(id).map(specificity);
    const better = () => {
      for (let i = 0; i < Math.max(ranks.length, best.ranks.length); i++) {
        const a = ranks[i] ?? -1;
        const b = best.ranks[i] ?? -1;
        if (a !== b) return a > b;
      }
      return false;
    };
    if (!best || better()) best = { id, params, ranks };
  }
  return best;
}
