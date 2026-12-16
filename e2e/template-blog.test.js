import assert from "node:assert/strict";
import { setup } from "./harness.js";

const { check, done, base } = await setup();

const html = async (path) => {
  const response = await fetch(base + path);
  return { response, text: await response.text() };
};

await check("posts are prerendered with their metadata and share image", async () => {
  const { response, text } = await html("/blog/hello-volt");
  assert.equal(response.status, 200);
  assert.match(text, /<title>Hello, volt\.rs · /);
  assert.match(text, /<meta property="og:image" content="[^"]*\/blog\/hello-volt\/opengraph-image\?/);
  assert.match(text, /<meta property="article:published_time" content="2026-12-01"/);
});

await check("unknown slugs answer 404", async () => {
  assert.equal((await fetch(`${base}/blog/nope`)).status, 404);
});

await check("the post share image is a 1200x630 PNG", async () => {
  const response = await fetch(`${base}/blog/hello-volt/opengraph-image`);
  const bytes = Buffer.from(await response.arrayBuffer());
  assert.equal(response.headers.get("content-type"), "image/png");
  assert.deepEqual([bytes.readUInt32BE(16), bytes.readUInt32BE(20)], [1200, 630]);
});

await check("the feed and sitemap list every post", async () => {
  const feed = (await html("/feed.xml")).text;
  const sitemap = (await html("/sitemap.xml")).text;
  for (const slug of ["hello-volt", "share-images", "likes-in-rust"]) {
    assert.match(feed, new RegExp(`/blog/${slug}</link>`));
    assert.match(sitemap, new RegExp(`/blog/${slug}</loc>`));
  }
});

await check("likes are counted by the Rust action", async () => {
  const count = async () => (await (await fetch(`${base}/api/likes/hello-volt`)).json()).count;
  const before = await count();
  const response = await fetch(`${base}/_volt/action/like_post`, {
    method: "POST",
    headers: { "content-type": "application/json", origin: base },
    body: JSON.stringify({ slug: "hello-volt" }),
  });
  assert.equal((await response.json()).data.count, before + 1);
  assert.equal(await count(), before + 1);
});

await done();
