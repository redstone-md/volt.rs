// Browser side of `[build] rsc = true`: decodes the Flight payloads of the document and of client navigations,
// loading each Client Component chunk the payload references.
import { createFromReadableStream } from "react-server-dom-webpack/client.browser";
import { installFlight } from "./flight.js";

const encoder = new TextEncoder();

installFlight({
  decode: (text) =>
    createFromReadableStream(
      new ReadableStream({
        start(controller) {
          controller.enqueue(encoder.encode(text));
          controller.close();
        },
      }),
    ),
});
