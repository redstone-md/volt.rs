// `ImageResponse` for share images and icons, as in `next/og`. JSX becomes a takumi node tree here; the
// server lays it out and draws it in Rust (the `og` feature of `voltrs`), off the render workers.
import { fromJsx } from "@takumi-rs/helpers/jsx";

const TYPES = { png: "image/png", jpeg: "image/jpeg", webp: "image/webp" };
const REMOTE = /^https?:\/\//i;
const CSS_URL = /url\(\s*["']?(https?:\/\/[^"')\s]+)/gi;

/** Remote image URLs of a tree: `<img src>` and `url(...)` in style values. */
function remoteImages(node, found = new Set()) {
  if (!node || typeof node !== "object") return found;
  if (typeof node.src === "string" && REMOTE.test(node.src)) found.add(node.src);
  for (const value of Object.values(node.style ?? {})) {
    if (typeof value === "string") for (const [, url] of value.matchAll(CSS_URL)) found.add(url);
  }
  for (const child of node.children ?? []) remoteImages(child, found);
  return found;
}

/** Fetches what the tree draws; an image that fails is drawn as nothing, as a browser shows a broken one. */
async function fetchImages(node) {
  const urls = [...remoteImages(node)];
  const bodies = await Promise.all(
    urls.map(async (url) => {
      try {
        const response = await fetch(url);
        return response.ok ? new Uint8Array(await response.arrayBuffer()) : null;
      } catch {
        return null;
      }
    }),
  );
  return { urls: urls.filter((_, i) => bodies[i]), bodies: bodies.filter(Boolean) };
}

/** Font bytes from an `ArrayBuffer` or any view of one, keeping only the bytes the view covers. */
const bytesOf = (data) =>
  ArrayBuffer.isView(data) ? new Uint8Array(data.buffer, data.byteOffset, data.byteLength) : new Uint8Array(data);

/** Fails before any header is sent when this server cannot draw images. */
function ensureRenderer() {
  if (typeof globalThis.__volt_og === "function") return;
  throw new Error(
    typeof document === "undefined"
      ? "ImageResponse needs the `og` feature: prebuilt `volt` binaries include it, and an app with its own " +
          'server enables it with `voltrs = { version = "...", features = ["og"] }` in Cargo.toml'
      : "ImageResponse renders on the server only",
  );
}

async function draw(element, { width, height, fonts = [], format }) {
  const { node, css } = await fromJsx(element);
  const images = await fetchImages(node);
  const request = {
    node,
    css,
    width,
    height,
    format,
    fonts: fonts.map(({ name, weight, style }) => ({ name, weight, style })),
    images: images.urls,
  };
  const buffers = [...fonts.map((font) => bytesOf(font.data)), ...images.bodies];
  const response = await globalThis.__volt_og(JSON.stringify(request), buffers);
  return new Uint8Array(await response.arrayBuffer());
}

/** A `Response` whose body is `element` drawn as an image, 1200×630 PNG unless `options` say otherwise. */
export class ImageResponse extends Response {
  constructor(element, options = {}) {
    const { width = 1200, height = 630, fonts, format = "png", status = 200, statusText, headers } = options;
    if (!TYPES[format]) throw new TypeError(`ImageResponse format must be png, jpeg or webp, not ${format}`);
    ensureRenderer();
    const body = new ReadableStream({
      async start(controller) {
        try {
          controller.enqueue(await draw(element, { width, height, fonts, format }));
          controller.close();
        } catch (error) {
          controller.error(error);
        }
      },
    });
    const cache =
      process.env.NODE_ENV === "development" ? "no-cache, no-store" : "public, immutable, no-transform, max-age=31536000";
    const merged = new Headers({ "content-type": TYPES[format], "cache-control": cache });
    new Headers(headers).forEach((value, name) => merged.set(name, value));
    super(body, { status, statusText, headers: merged });
  }
}
