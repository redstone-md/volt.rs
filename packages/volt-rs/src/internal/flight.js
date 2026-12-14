// React Server Components (`[build] rsc = true`): the Flight hooks the generated entries install, and the
// views built from a Flight payload. Without them, App Router pages render as before.

/** `decode(text)` turns a payload into its model; on the server, `render(route, state)` also renders one. */
let hooks = null;

export function installFlight(installed) {
  hooks = installed;
}

export const flightEnabled = () => hooks !== null;

/**
 * A key no copy of the state serializes: the payloads of a server render by route, shared with the retries that
 * show an access fallback; the not-found and error routes render payloads of their own.
 */
const PAYLOADS = Symbol("flight");

/** The Flight payload of an App Router page state, as text. */
export function renderFlight(route, state) {
  if (!hooks?.render) throw new Error("Server Components render on the server only");
  return hooks.render(route, state);
}

/**
 * The view of an App Router page from its Flight payload: `state.flight` after a client navigation or in the
 * hydrated document, else rendered on the server. `flight` is the text, which the server inlines for hydration.
 */
export async function flightView(route, state) {
  let text = state.flight;
  if (text == null) {
    const key = `${state.route} ${state.globalError === true}`;
    state[PAYLOADS] ??= new Map();
    if (!state[PAYLOADS].has(key)) state[PAYLOADS].set(key, renderFlight(route, state));
    text = await state[PAYLOADS].get(key);
  }
  const model = await hooks.decode(text);
  return { route, state, metadata: model.metadata ?? null, rsc: model, flight: text };
}

/** A script that hands the payload of the server render to the browser, safe inside `<script>`. */
export function flightScript(text) {
  // `JSON.stringify` leaves `<`, which could close the script; line separators are valid in scripts since ES2019.
  const json = JSON.stringify(text).replace(/</g, "\\u003c");
  return `<script>self.__VOLT_FLIGHT__=${json}</script>`;
}
