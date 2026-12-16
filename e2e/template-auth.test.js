import assert from "node:assert/strict";
import { setup } from "./harness.js";

const { browser, check, done, base } = await setup();

const signUp = async (page, name, email, password) => {
  await page.goto(`${base}/sign-up`);
  await page.fill('input[name="name"]', name);
  await page.fill('input[name="email"]', email);
  await page.fill('input[name="password"]', password);
  await page.click('button[type="submit"]');
};

await check("middleware sends visitors without a session to sign-in, keeping the target", async () => {
  const response = await fetch(`${base}/dashboard`, { redirect: "manual" });
  assert.equal(response.status, 307);
  assert.equal(new URL(response.headers.get("location")).search, "?next=%2Fdashboard");
});

await check("sign-up shows the Rust validation errors next to the fields", async () => {
  const page = await browser.newPage();
  await signUp(page, "Ada", "ada@example.com", "short");
  await page.getByText("Use 8 to 128 characters").waitFor();
  await page.close();
});

const admin = await browser.newContext();
await check("the first account signs in, becomes admin and lists its session", async () => {
  const page = await admin.newPage();
  await signUp(page, "Ada", "ada@example.com", "correct horse battery");
  await page.waitForURL(`${base}/dashboard`);
  await page.getByText("this device").waitFor();
  assert.match(await page.textContent("h1"), /Hi, Ada/);
  const cookie = (await admin.cookies()).find((c) => c.name === "session");
  assert.ok(cookie?.httpOnly, "session cookie is httpOnly");
  assert.ok(!cookie.value.includes("-"), "session id is encrypted");
  await page.goto(`${base}/admin`);
  await page.getByRole("cell", { name: "ada@example.com" }).waitFor();
});

await check("the admin guard answers 403 to other accounts", async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await signUp(page, "Bob", "bob@example.com", "hunter2hunter2");
  await page.waitForURL(`${base}/dashboard`);
  const response = await page.goto(`${base}/admin`);
  assert.equal(response.status(), 403);
  await page.getByText("Admins only").waitFor();
  // The same forbidden.tsx after a client navigation.
  await page.goto(`${base}/dashboard`);
  await page.click('nav a[href="/admin"]');
  await page.getByText("Admins only").waitFor();
  await context.close();
});

await check("actions behind a guard refuse calls without a session", async () => {
  const response = await fetch(`${base}/_volt/action/revoke_session`, {
    method: "POST",
    headers: { "content-type": "application/json", origin: base },
    body: JSON.stringify({ id: "x" }),
  });
  assert.equal(response.status, 401);
});

await check("signing out revokes the session on the server", async () => {
  const page = await admin.newPage();
  await page.goto(`${base}/dashboard`);
  const session = (await admin.cookies()).find((c) => c.name === "session").value;
  await page.click('button:has-text("Sign out")');
  await page.waitForURL(`${base}/`);
  const response = await fetch(`${base}/dashboard`, { headers: { cookie: `session=${session}` } });
  assert.equal(response.status, 401);
  assert.match(await response.text(), /Your session has ended/);
});

await admin.close();
await done();
