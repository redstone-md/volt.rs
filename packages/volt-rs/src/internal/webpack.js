// The module loading that react-server-dom-webpack expects, for `[build] rsc = true`: `__webpack_require__`
// returns a Client Component module by id once `__webpack_chunk_load__` loaded it. This module is imported
// first by the generated entries, because the Flight client reads these globals when it is evaluated.
const loaders = {};
const loaded = {};

globalThis.__webpack_require__ = (id) => loaded[id];
// Chunk file names, which volt does not use: ids name modules, loaded by `__webpack_chunk_load__`.
globalThis.__webpack_require__.u = (id) => id;
// Read by the development Flight client for its debug info.
globalThis.__webpack_get_script_filename__ = (id) => id;
globalThis.__webpack_chunk_load__ = async (id) => {
  if (!(id in loaded)) loaded[id] = await loaders[id]();
};

/** Client Component modules by id: loaded namespaces on the server, `() => import(...)` in the browser. */
export function registerClients(modules) {
  for (const [id, module] of Object.entries(modules)) {
    if (typeof module === "function") loaders[id] = module;
    else loaded[id] = module;
  }
}
