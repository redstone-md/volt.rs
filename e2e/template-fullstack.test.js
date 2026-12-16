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

await check("protected pages redirect to sign-in, keeping the target", async () => {
  const response = await fetch(`${base}/settings`, { redirect: "manual" });
  assert.equal(response.status, 307);
  assert.equal(new URL(response.headers.get("location")).search, "?next=%2Fsettings");
});

await check("sign-up shows the Rust validation errors next to the fields", async () => {
  const page = await browser.newPage();
  await signUp(page, "Ada", "not-an-email@x", "short");
  await page.getByText("Use 8 to 128 characters").waitFor();
  await page.getByText("Enter a valid email address").waitFor();
  await page.close();
});

const admin = await browser.newContext();
await check("the first account becomes admin, lands on the dashboard and must confirm its email", async () => {
  const page = await admin.newPage();
  await signUp(page, "Ada Lovelace", "ada@example.com", "correct horse battery");
  await page.waitForURL(`${base}/dashboard`);
  await page.getByRole("heading", { name: "Hi, Ada Lovelace" }).waitFor();
  await page.getByText("Confirm your email").first().waitFor();
  const cookie = (await admin.cookies()).find((c) => c.name === "session");
  assert.ok(cookie?.httpOnly, "session cookie is httpOnly");
});

await check("settings update the profile and list this device", async () => {
  const page = await admin.newPage();
  await page.goto(`${base}/settings`);
  await page.getByText("this device").waitFor();
  await page.fill('input[name="name"]', "Ada King");
  await page.getByRole("button", { name: "Save profile" }).click();
  await page.getByText("Ada King").first().waitFor();
  await page.close();
});

await check("a duplicate email is refused on its field", async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await signUp(page, "Copy", "ADA@example.com", "another password");
  await page.getByText("An account with this email already exists").waitFor();
  await context.close();
});

await check("members get 403 from the admin area, admins can promote them", async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await signUp(page, "Bob", "bob@example.com", "hunter2hunter2");
  await page.waitForURL(`${base}/dashboard`);
  const response = await page.goto(`${base}/admin/users`);
  assert.equal(response.status(), 403);
  const adminPage = await admin.newPage();
  await adminPage.goto(`${base}/admin/users?q=bob`);
  await adminPage.getByRole("button", { name: "Make admin" }).click();
  await adminPage.getByRole("button", { name: "Make member" }).waitFor();
  const again = await page.goto(`${base}/admin/users`);
  assert.equal(again.status(), 200);
  await context.close();
});

await check("sign-in rejects a wrong password and accepts the right one", async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await page.goto(`${base}/sign-in?next=/settings`);
  await page.fill('input[name="email"]', "bob@example.com");
  await page.fill('input[name="password"]', "wrong password");
  await page.click('button[type="submit"]');
  await page.getByText("Wrong email or password").waitFor();
  await page.fill('input[name="password"]', "hunter2hunter2");
  await page.click('button[type="submit"]');
  await page.waitForURL(`${base}/settings`);
  await context.close();
});

await check("forgot-password answers the same for unknown addresses", async () => {
  const page = await browser.newPage();
  await page.goto(`${base}/forgot-password`);
  await page.fill('input[name="email"]', "nobody@example.com");
  await page.click('button[type="submit"]');
  await page.getByText("a reset link is on its way").waitFor();
  await page.close();
});

await check("an unknown OAuth provider is a 404 and email links reject bad tokens", async () => {
  assert.equal((await fetch(`${base}/auth/github`, { redirect: "manual" })).status, 404);
  const page = await browser.newPage();
  await page.goto(`${base}/verify-email?token=bogus`);
  await page.getByRole("button", { name: "Confirm my email" }).click();
  await page.getByText("This link is invalid or has expired").waitFor();
  await page.close();
});

await check("actions behind a guard refuse calls without a session", async () => {
  const response = await fetch(`${base}/_volt/action/delete_user`, {
    method: "POST",
    headers: { "content-type": "application/json", origin: base },
    body: JSON.stringify({ id: "x" }),
  });
  assert.equal(response.status, 401);
});

await check("signing out ends the session", async () => {
  const page = await admin.newPage();
  await page.goto(`${base}/dashboard`);
  await page.getByRole("button", { name: "Sign out" }).click();
  await page.waitForURL(`${base}/`);
  const response = await page.goto(`${base}/dashboard`);
  assert.match(response.url(), /\/sign-in/);
});

await admin.close();
await done();
