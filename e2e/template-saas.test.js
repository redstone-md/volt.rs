import assert from "node:assert/strict";
import { createHmac } from "node:crypto";
import { setup } from "./harness.js";

// Runs against a release build started with STRIPE_WEBHOOK_SECRET=whsec_test and STRIPE_PRICE_PRO_MONTHLY=price_pro.
const { browser, check, done, base } = await setup();

const signUp = async (page, name, email) => {
  await page.fill('input[name="name"]', name);
  await page.fill('input[name="email"]', email);
  await page.fill('input[name="password"]', "correct horse battery");
  await page.click('button[type="submit"]');
};

const invite = async (page, email) => {
  await page.fill('input[name="email"]', email);
  await page.getByRole("button", { name: "Send invite" }).click();
};

const webhook = (event, secret = "whsec_test") => {
  const body = JSON.stringify(event);
  const timestamp = Math.floor(Date.now() / 1000);
  const signature = createHmac("sha256", secret).update(`${timestamp}.${body}`).digest("hex");
  return fetch(`${base}/api/stripe/webhook`, {
    method: "POST",
    headers: { "content-type": "application/json", "stripe-signature": `t=${timestamp},v1=${signature}` },
    body,
  });
};

await check("the landing and pricing pages list the plans", async () => {
  const page = await browser.newPage();
  await page.goto(`${base}/pricing`);
  for (const name of ["Free", "Pro", "Business"]) await page.getByRole("heading", { name, exact: true }).waitFor();
  await page.getByRole("radio", { name: /Yearly/ }).click();
  await page.getByText("$16").waitFor();
  await page.close();
});

const owner = await browser.newContext();
const ownerPage = await owner.newPage();
let inviteLink;

await check("an owner creates a team and invites people up to the free seats", async () => {
  await ownerPage.goto(`${base}/sign-up`);
  await signUp(ownerPage, "Olivia Owner", "olivia@example.com");
  await ownerPage.waitForURL(`${base}/dashboard`);
  await ownerPage.goto(`${base}/teams`);
  await ownerPage.fill('input[name="name"]', "Acme Inc");
  await ownerPage.getByRole("button", { name: "Create team" }).click();
  await ownerPage.waitForURL(`${base}/teams/acme-inc`);
  await invite(ownerPage, "bob@example.com");
  inviteLink = await ownerPage.locator("code").textContent();
  assert.match(inviteLink, /\/invite\?token=/);
  await invite(ownerPage, "carol@example.com");
  await ownerPage.getByText("Invitation sent to carol@example.com").waitFor();
  await invite(ownerPage, "dave@example.com");
  await ownerPage.getByText("Your plan has no free seats").waitFor();
});

const bob = await browser.newContext();
await check("an invitation link survives sign-up and adds the invited account", async () => {
  const page = await bob.newPage();
  const link = new URL(inviteLink);
  await page.goto(`${base}${link.pathname}${link.search}`);
  await page.waitForURL(/\/sign-in\?next=/);
  await page.getByRole("link", { name: "Create one" }).click();
  await signUp(page, "Bob Builder", "bob@example.com");
  await page.waitForURL(/\/invite\?token=/);
  await page.getByRole("button", { name: "Accept invitation" }).click();
  await page.waitForURL(`${base}/teams/acme-inc`);
  await page.locator("li", { hasText: "Bob Builder" }).getByText("member", { exact: true }).waitFor();
  assert.equal(await page.getByRole("button", { name: "Send invite" }).count(), 0, "members cannot invite");
});

await check("people outside a team get a 404 for it", async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await page.goto(`${base}/sign-up`);
  await signUp(page, "Eve", "eve@example.com");
  await page.waitForURL(`${base}/dashboard`);
  assert.equal((await page.goto(`${base}/teams/acme-inc`)).status(), 404);
  await context.close();
});

await check("the owner promotes a member to admin", async () => {
  await ownerPage.reload();
  await ownerPage.getByRole("button", { name: "Make admin" }).click();
  await ownerPage.getByRole("button", { name: "Make member" }).waitFor();
});

await check("without Stripe keys a release build refuses to change plans", async () => {
  await ownerPage.goto(`${base}/teams/acme-inc/billing`);
  await ownerPage.getByRole("button", { name: "Switch to Pro" }).click();
  await ownerPage.getByText("Billing is not set up").first().waitFor();
});

await check("webhooks need a valid signature", async () => {
  const event = { type: "customer.subscription.updated", data: { object: {} } };
  assert.equal((await webhook(event, "whsec_wrong")).status, 400);
  const unsigned = await fetch(`${base}/api/stripe/webhook`, { method: "POST", body: JSON.stringify(event) });
  assert.equal(unsigned.status, 400);
});

await check("a signed subscription event upgrades the team and lifts the seat limit", async () => {
  const data = JSON.parse(await ownerPage.locator("#__VOLT_DATA__").textContent());
  const teamId = JSON.stringify(data).match(/"id":"([0-9a-f-]{36})","name":"Acme Inc"/)?.[1];
  assert.ok(teamId, "team id in the page data");
  const subscription = {
    id: "sub_1",
    customer: "cus_1",
    status: "active",
    metadata: { team_id: teamId },
    items: { data: [{ price: { id: "price_pro" }, current_period_end: Math.floor(Date.now() / 1000) + 86400 * 30 }] },
  };
  const response = await webhook({ type: "customer.subscription.updated", data: { object: subscription } });
  assert.equal(response.status, 200);
  await ownerPage.reload();
  await ownerPage.getByText("Pro plan").waitFor();
  await ownerPage.getByText("3 / 10").waitFor();
  await ownerPage.goto(`${base}/teams/acme-inc`);
  await invite(ownerPage, "dave@example.com");
  await ownerPage.getByText("Invitation sent to dave@example.com").waitFor();
});

await check("an active subscription keeps the team from being deleted", async () => {
  await ownerPage.getByRole("button", { name: "Delete team" }).click();
  await ownerPage.getByText("cancel the subscription before deleting the team").waitFor();
});

await bob.close();
await owner.close();
await done();
