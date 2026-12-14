import { routerEvents } from "./events.js";

// The `Link` whose navigation is in flight. Only the latest clicked link reports pending, as in Next.js.
let active = null;
const listeners = new Set();

function setActive(token) {
  if (active === token) return;
  active = token;
  for (const listener of listeners) listener();
}

// Any navigation that starts or ends after a click supersedes it; the clicked link sets itself again right
// after its own navigation has started.
for (const type of ["routeChangeStart", "routeChangeComplete", "routeChangeError"]) {
  routerEvents.on(type, () => setActive(null));
}

export const linkStatus = {
  subscribe(listener) {
    listeners.add(listener);
    return () => listeners.delete(listener);
  },
  isActive: (token) => active === token,
  start: setActive,
};
