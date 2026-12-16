/** Carries the page to return to between the sign-in and sign-up pages. */
export function withNext(path: string, next: string | undefined) {
  return next ? `${path}?next=${encodeURIComponent(next)}` : path;
}
