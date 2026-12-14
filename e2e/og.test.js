import assert from "node:assert/strict";
import { setup } from "./harness.js";

const { check, done, base } = await setup();

/** Width and height from a PNG's IHDR chunk. */
const pngSize = (bytes) => [bytes.readUInt32BE(16), bytes.readUInt32BE(20)];
const image = async (path) => {
  const response = await fetch(base + path);
  return { response, bytes: Buffer.from(await response.arrayBuffer()) };
};

await check("ImageResponse from next/og renders a 1200x630 PNG", async () => {
  const { response, bytes } = await image("/og?title=Hello");
  assert.equal(response.status, 200);
  assert.equal(response.headers.get("content-type"), "image/png");
  assert.equal(response.headers.get("cache-control"), "public, immutable, no-transform, max-age=31536000");
  assert.deepEqual([...bytes.subarray(0, 8)], [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
  assert.deepEqual(pngSize(bytes), [1200, 630]);
});

await check("the drawn text follows the request", async () => {
  const [a, b] = await Promise.all([image("/og?title=One"), image("/og?title=Two")]);
  assert.notDeepEqual(a.bytes, b.bytes);
});

await check("components, JPEG output and custom headers", async () => {
  const { response, bytes } = await image("/og/custom");
  assert.equal(response.headers.get("content-type"), "image/jpeg");
  assert.equal(response.headers.get("cache-control"), "public, max-age=60");
  assert.deepEqual([...bytes.subarray(0, 2)], [0xff, 0xd8]);
});

await check("an image the server may not fetch is left out", async () => {
  const { response, bytes } = await image("/og/remote");
  assert.equal(response.status, 200);
  assert.deepEqual(pngSize(bytes), [200, 100]);
});

await check("opengraph-image.tsx is linked from the head with its size and alt", async () => {
  const html = await (await fetch(base + "/")).text();
  const url = /<meta property="og:image" content="([^"]+)"/.exec(html)?.[1];
  assert.match(url ?? "", /\/opengraph-image\?[0-9a-z]+$/);
  assert.match(html, /<meta property="og:image:width" content="1200"/);
  assert.match(html, /<meta property="og:image:alt" content="volt.rs share image"/);
  assert.match(html, /<link rel="icon" href="\/icon\?[0-9a-z]+" type="image\/png" sizes="32x32"/);
  const { response, bytes } = await image(new URL(url).pathname);
  assert.equal(response.headers.get("content-type"), "image/png");
  assert.deepEqual(pngSize(bytes), [1200, 630]);
  assert.deepEqual(pngSize((await image("/icon")).bytes), [32, 32]);
});

await check("an image script in a dynamic segment receives its params", async () => {
  const html = await (await fetch(base + "/blog/hello")).text();
  assert.match(html, /<meta property="og:image" content="[^"]*\/blog\/hello\/opengraph-image\?/);
  const [a, b] = await Promise.all([image("/blog/hello/opengraph-image"), image("/blog/world/opengraph-image")]);
  assert.deepEqual(pngSize(a.bytes), [600, 315]);
  assert.notDeepEqual(a.bytes, b.bytes);
});

await done();
