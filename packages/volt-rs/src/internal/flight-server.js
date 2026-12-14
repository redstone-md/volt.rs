// Server side of `[build] rsc = true`: renders the Flight payload of a page with the Server Components bundle,
// evaluated before this one, and decodes it into React elements for the server render.
import { createFromReadableStream } from "react-server-dom-webpack/client.edge";
import { installFlight } from "./flight.js";

/** Every Client Component reference resolves to its module, all of which the server bundle holds. */
const moduleMap = new Proxy({}, { get: (_, id) => new Proxy({}, { get: (_, name) => ({ id, chunks: [], name }) }) });
const serverConsumerManifest = { moduleMap, serverModuleMap: null, moduleLoading: null };

const encoder = new TextEncoder();

/** A stream of the payload text. */
const textStream = (text) =>
  new ReadableStream({
    start(controller) {
      controller.enqueue(encoder.encode(text));
      controller.close();
    },
  });

installFlight({
  render: (route, state) => globalThis.__VOLT_RSC__.render(route, state),
  decode: (text) => createFromReadableStream(textStream(text), { serverConsumerManifest }),
});
