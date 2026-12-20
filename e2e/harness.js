// Shared helpers for fixture tests: `const { browser, check, done, base } = await setup();`
import { createRequire } from "node:module";

export async function setup() {
  const { chromium } = createRequire(import.meta.url)("playwright");
  const browser = await chromium.launch();
  const failures = [];
  const base = process.env.BASE_URL ?? "http://localhost:3900";
  async function check(name, body) {
    try {
      await body();
      console.log(`ok   ${name}`);
    } catch (error) {
      failures.push(name);
      console.log(`FAIL ${name}\n     ${String(error?.message ?? error).split("\n")[0]}`);
    }
  }
  async function done() {
    await browser.close();
    if (failures.length) {
      console.log(`\n${failures.length} failed`);
      process.exit(1);
    }
  }
  return { browser, check, done, base };
}

/**
 * Presses Back from an entry the page pushed itself with `history.pushState`, and resolves to how far that
 * scrolled the page and how many route data requests it started. The router requests data from its popstate
 * handler, so two frames after Back any reload has begun.
 */
export async function backFromPushedEntry(page) {
  const before = await page.evaluate(() => {
    window.__dataRequests = 0;
    const fetch = window.fetch;
    window.fetch = (input, init) => {
      if (String(input).includes("/_volt/data")) window.__dataRequests++;
      return fetch(input, init);
    };
    return window.scrollY;
  });
  await page.goBack();
  return page.evaluate(async (before) => {
    await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    return { scrolled: window.scrollY - before, requests: window.__dataRequests };
  }, before);
}
