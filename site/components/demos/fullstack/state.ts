// In-memory accounts for the fullstack demo and the templates built on it (saas, store).

export type Provider = "github" | "google" | "discord";
export type Account = { name: string; email: string; role: "admin" | "user"; verified: boolean; providers: Provider[]; password?: string };
export type Device = { id: number; label: string; where: string; current: boolean };
export type Accounts = { users: Account[]; me: string | null; devices: Device[]; mail: { to: string; subject: string; link: string }[] };

export const PROVIDERS: { id: Provider; label: string }[] = [
  { id: "github", label: "GitHub" },
  { id: "google", label: "Google" },
  { id: "discord", label: "Discord" },
];

export const seedAccounts = (): Accounts => ({
  users: [
    { name: "Ada King", email: "ada@example.com", role: "admin", verified: true, providers: ["github"], password: "volt-demo" },
    { name: "Bob Builder", email: "bob@example.com", role: "user", verified: true, providers: [] },
    { name: "Chen Wu", email: "chen@example.com", role: "user", verified: false, providers: ["google"] },
  ],
  me: null,
  devices: [
    { id: 2, label: "Safari on iPhone", where: "Lisbon · 2 hours ago", current: false },
    { id: 3, label: "Firefox on Linux", where: "Berlin · yesterday", current: false },
  ],
  mail: [],
});

export const current = (a: Accounts) => a.users.find((u) => u.email === a.me) ?? null;
export const initials = (name: string) => name.split(/\s+/).map((p) => p[0]).join("").slice(0, 2).toUpperCase();

/** Signs `email` in on this device, replacing an older session of this device. */
export function signIn(a: Accounts, email: string): Accounts {
  return { ...a, me: email, devices: [{ id: Date.now(), label: "Chrome on this computer", where: "Here · now", current: true }, ...a.devices.filter((d) => !d.current)] };
}
