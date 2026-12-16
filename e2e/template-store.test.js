import assert from "node:assert/strict";
import { setup } from "./harness.js";

const { browser, check, done, base } = await setup();

await check("the storefront renders seeded categories and products", async () => {
  const text = await (await fetch(`${base}/`)).text();
  assert.match(text, /Footwear/);
  assert.match(text, /Arc Mug/);
});

await check("a category page lists its subtree and filters by brand from the query string", async () => {
  const page = await browser.newPage();
  await page.goto(`${base}/catalog/footwear?brand=Stride%20Lab`);
  const titles = await page.locator('a[href^="/products/"] h3').allTextContents();
  assert.deepEqual(titles.sort(), ["Drift Low", "Pulse Runner"]);
  await page.close();
});

await check("unknown products answer 404", async () => {
  assert.equal((await fetch(`${base}/products/nope`)).status, 404);
});

const admin = await browser.newContext();
let key;
await check("the first account is admin and creates an exchange API key", async () => {
  const page = await admin.newPage();
  await page.goto(`${base}/sign-up`);
  await page.fill('input[name="name"]', "Ada");
  await page.fill('input[name="email"]', "ada@example.com");
  await page.fill('input[name="password"]', "correct horse battery");
  await page.click('button[type="submit"]');
  await page.waitForURL(`${base}/dashboard`);
  await page.goto(`${base}/admin/exchange`);
  await page.fill('input[name="name"]', "e2e");
  await page.click('button[type="submit"]:has-text("Create")');
  key = (await page.locator("code", { hasText: "vsk_" }).first().textContent()).trim();
  assert.match(key, /^vsk_/);
  await page.close();
});

const importStock = (records, token = key) =>
  fetch(`${base}/api/exchange/v1/stock`, {
    method: "PUT",
    headers: { "content-type": "application/json", authorization: `Bearer ${token}` },
    body: JSON.stringify(records),
  });

await check("the JSON exchange refuses a wrong key and imports stock with a valid one", async () => {
  assert.equal((await importStock([], "vsk_bad_key")).status, 401);
  const response = await importStock([
    { sku: "MG-ARC", warehouse: "MAIN", onHand: 1 },
    { sku: "MG-ARC", warehouse: "EAST", onHand: 2 },
  ]);
  assert.equal(response.status, 200, await response.clone().text());
  const report = await response.json();
  assert.equal(report.updated + report.created, 2, JSON.stringify(report));
});

let number;
await check("a guest adds to cart and checks out with cash on delivery", async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await page.goto(`${base}/products/arc-mug`);
  await page.getByText("3 in stock").waitFor();
  const add = page.getByRole("button", { name: /Add to cart|Added/ });
  for (let i = 0; i < 3; i++) {
    await add.click();
    await page.waitForFunction(() => ![...document.querySelectorAll("button")].some((b) => b.disabled && /Add/.test(b.textContent)));
  }
  await page.goto(`${base}/cart`);
  await page.getByText("Arc Mug").first().waitFor();
  await page.goto(`${base}/checkout`);
  await page.fill('input[name="email"]', "guest@example.com");
  await page.fill('input[name="name"]', "Grace Guest");
  // The radios are visually hidden inside their cards, so pick the cards.
  await page.click('label:has(input[name="shippingMethod"][value="pickup"])');
  await page.click('label:has(input[name="paymentMethod"][value="cod"])');
  await page.click('button[type="submit"]');
  await page.waitForURL(/\/orders\//);
  number = decodeURIComponent(page.url().split("/orders/").pop());
  // The URL changes before the order page has rendered its heading.
  await page.getByRole("heading", { level: 1, name: `Order ${number}` }).waitFor();
  await context.close();
});

await check("checkout reserved the stock across both warehouses by priority", async () => {
  const page = await admin.newPage();
  await page.goto(`${base}/admin/orders`);
  await page.getByRole("link", { name: number }).click();
  await page.getByText("× 1 from Main warehouse").waitFor();
  await page.getByText("× 2 from East hub").waitFor();
  const product = await fetch(`${base}/products/arc-mug`).then((r) => r.text());
  assert.match(product, /Out of stock/);
  await page.close();
});

await check("the exchange lists the new order for an outside system", async () => {
  const response = await fetch(`${base}/api/exchange/v1/orders`, { headers: { authorization: `Bearer ${key}` } });
  const orders = await response.json();
  assert.ok(orders.items.some((o) => o.number === number), JSON.stringify(orders).slice(0, 300));
});

await done();
