import assert from "node:assert/strict";
import { setup } from "./harness.js";

const { browser, check, done, base } = await setup();

await check("the overview shows numbers computed by the Rust loader", async () => {
  const text = await (await fetch(`${base}/`)).text();
  assert.match(text, /Revenue this month/);
  assert.match(text, /\$[\d,]+\.\d\d/);
});

await check("filters, search and pagination come from the query string", async () => {
  const page = await browser.newPage();
  await page.goto(`${base}/orders?status=paid`);
  const badges = await page.locator("tbody td:nth-child(3)").allTextContents();
  assert.ok(badges.length > 0 && badges.every((b) => b === "paid"), badges.join());
  await page.goto(`${base}/orders?page=2`);
  assert.equal(await page.locator("tbody tr").first().locator("td").first().textContent(), "#11");
  await page.fill('input[name="q"]', "grace");
  await page.click('button:has-text("Search")');
  await page.waitForURL(/q=grace/);
  const customers = await page.locator("tbody td:nth-child(2)").allTextContents();
  assert.ok(customers.length > 0 && customers.every((c) => c.startsWith("Grace Hopper")), customers.join());
  await page.close();
});

await check("a status change runs the Rust action and refreshes the page", async () => {
  const page = await browser.newPage();
  await page.goto(`${base}/orders/2`);
  await page.click('button[value="shipped"]');
  // The refreshed loader data marks the new status as the selected button.
  await page.waitForFunction(() => document.querySelector('button[value="shipped"]')?.className.includes("bg-primary"));
  await page.goto(`${base}/orders?status=shipped`);
  assert.ok((await page.locator("tbody td:first-child").allTextContents()).includes("#2"));
  await page.close();
});

await check("unknown orders answer 404", async () => {
  assert.equal((await fetch(`${base}/orders/999`)).status, 404);
});

await done();
