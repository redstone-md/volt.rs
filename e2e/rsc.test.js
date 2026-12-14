import assert from "node:assert/strict";
import { setup } from "./harness.js";

const { browser, check, done, base } = await setup();

await check("a Server Component page renders on the server with its client component", async () => {
  const response = await fetch(base, { headers: { "x-test": "hello" } });
  const html = await response.text();
  assert.equal(response.status, 200);
  assert.match(html, /<h1 class="server-styled">Home<\/h1>/);
  assert.match(html, /header (<!-- -->)?hello/);
  assert.match(html, /count (<!-- -->)?41/);
  assert.match(html, /self\.__VOLT_FLIGHT__=/);
  assert.match(html, /<title>RSC fixture<\/title>/);
});

await check("Server Component code stays out of the browser bundles", async () => {
  const html = await (await fetch(base)).text();
  const scripts = [...html.matchAll(/(?:src|href)="([^"]+\.js)"/g)].map((m) => m[1]);
  assert.ok(scripts.length > 0);
  for (const script of scripts) {
    const code = await (await fetch(base + script)).text();
    assert.ok(!code.includes("server-only-7f3a"), `${script} holds Server Component code`);
  }
});

const page = await browser.newPage();
const errors = [];
page.on("pageerror", (error) => errors.push(error.message));

await check("client components hydrate and keep state", async () => {
  await page.goto(base);
  await page.click("#counter");
  await page.locator("#counter", { hasText: "count 42" }).waitFor();
  await page.click("#visits");
  await page.locator("#visits", { hasText: "visits 1" }).waitFor();
  assert.deepEqual(errors, []);
});

await check("client navigation renders the next page from its payload and keeps the layout", async () => {
  await page.click("a[href='/about']");
  await page.locator("#about", { hasText: "About a+b" }).waitFor();
  await page.locator("#action-error", { hasText: "ActionError 409" }).waitFor();
  assert.equal(await page.title(), "About from the server");
  await page.locator("#visits", { hasText: "visits 1" }).waitFor();
  await page.click("a[href='/']");
  await page.locator("#counter", { hasText: "count 41" }).waitFor();
  assert.deepEqual(errors, []);
});

await check("notFound() in a Server Component renders not-found with status 404", async () => {
  const response = await fetch(`${base}/missing`);
  assert.equal(response.status, 404);
  assert.match(await response.text(), /Nothing here/);
});

await check("an error.tsx Client Component catches a Server Component error after navigation", async () => {
  assert.equal((await fetch(`${base}/boom`)).status, 500);
  await page.goto(base);
  await page.click("a[href='/boom']");
  await page.locator("#boom-error").waitFor();
  await page.locator("nav").waitFor();
});

await page.close();
await done();
