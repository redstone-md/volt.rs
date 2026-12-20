import assert from "node:assert/strict";
import { setup } from "./harness.js";

const { browser, check, done, base } = await setup();
const page = await browser.newPage();
const errors = [];
page.on("pageerror", (error) => errors.push(error.message));

await check("renders and navigates on the client", async () => {
  await page.goto(base, { waitUntil: "networkidle" });
  assert.equal(await page.title(), "basic");
  await page.click("a[href='/second']");
  await page.locator("h1", { hasText: "Second" }).waitFor();
  assert.equal(await page.title(), "Second · basic");
});

await check("an unset public variable reads as undefined in the browser", async () => {
  await page.goto(base, { waitUntil: "networkidle" });
  assert.equal(await page.locator("#banner").textContent(), "no banner");
  assert.deepEqual(errors, []);
});

await check("Back from an entry the page pushed keeps the scroll position and data", async () => {
  await page.goto(`${base}/overlay`, { waitUntil: "networkidle" });
  await page.click("#open");
  await page.locator("#overlay").waitFor();
  const before = await page.evaluate(() => window.scrollY);
  assert.ok(before > 0, "the button is below the fold");
  const requests = [];
  page.on("request", (request) => request.url().includes("/_volt/data") && requests.push(request.url()));
  await page.goBack();
  await page.waitForTimeout(300);
  assert.equal(await page.evaluate(() => window.scrollY), before);
  assert.deepEqual(requests, []);
});

await done();
