import { useState } from "react";

import { useDemo } from "@/components/demo/kit";
import { Badge, Button, Card, Input, Label } from "@/components/demo/ui";
import { type Accounts, current, initials, PROVIDERS } from "./state";
import { PageTitle } from "./shell";

type Props = { a: Accounts; set: (a: Accounts) => void };

export function Dashboard({ a, set }: Props) {
  const { go, log } = useDemo();
  const me = current(a)!;
  const mail = a.mail.find((m) => m.to === me.email);
  return (
    <>
      <PageTitle title={`Hello, ${me.name.split(" ")[0]}`} sub="Your loader ran behind the signed_in guard." />
      {!me.verified && (
        <Card tone="dark" className="mb-4 flex flex-wrap items-center gap-3 border-amber-400/30 bg-amber-400/5 p-4 text-sm">
          <span className="text-amber-200">Confirm your email address to unlock everything.</span>
          {mail ? (
            <Button tone="dark" variant="outline" className="ml-auto" onClick={() => {
              set({ ...a, users: a.users.map((u) => (u.email === me.email ? { ...u, verified: true } : u)) });
              log({ kind: "loader", name: "verify_email_page", detail: `token ${mail.link.split("=")[1]} checked, single use`, file: "server/modules/auth" });
              go(mail.link);
            }}>Open the email</Button>
          ) : (
            <Button tone="dark" variant="outline" className="ml-auto" onClick={() => log({ kind: "action", name: "resend_verification", detail: "rate limited to one a minute" })}>Resend</Button>
          )}
        </Card>
      )}
      <div className="grid gap-3 @3xl:grid-cols-3">
        {[["Sign-in methods", `${me.password ? 1 : 0} password, ${me.providers.length} provider${me.providers.length === 1 ? "" : "s"}`], ["Active sessions", String(a.devices.length)], ["Role", me.role]].map(([k, v]) => (
          <Card key={k} tone="dark" className="p-4"><p className="text-sm text-zinc-400">{k}</p><p className="mt-1 text-lg font-semibold capitalize">{v}</p></Card>
        ))}
      </div>
    </>
  );
}

export function Settings({ a, set }: Props) {
  const { log } = useDemo();
  const me = current(a)!;
  const [name, setName] = useState(me.name);
  const [saved, setSaved] = useState(false);
  const save = (patch: Partial<typeof me>) => set({ ...a, users: a.users.map((u) => (u.email === me.email ? { ...u, ...patch } : u)) });
  return (
    <>
      <PageTitle title="Settings" sub="Your profile, sign-in methods and devices." />
      <div className="space-y-4">
        <Card tone="dark" className="p-5">
          <p className="font-semibold">Profile</p>
          <form className="mt-4 flex flex-wrap items-end gap-3" onSubmit={(e) => { e.preventDefault(); save({ name }); setSaved(true); log({ kind: "action", name: "update_profile", detail: `{ name: "${name}" }`, file: "server/modules/account" }); }}>
            <div className="min-w-48 flex-1"><Label htmlFor="fs-name">Name</Label><Input tone="dark" id="fs-name" value={name} onChange={(e) => { setName(e.target.value); setSaved(false); }} /></div>
            <Button tone="dark" type="submit">{saved ? "Saved" : "Save profile"}</Button>
          </form>
        </Card>
        <Card tone="dark" className="p-5">
          <p className="font-semibold">Sign-in methods</p>
          <ul className="mt-3 divide-y divide-white/10 text-sm">
            {PROVIDERS.map((p) => {
              const linked = me.providers.includes(p.id);
              return (
                <li key={p.id} className="flex items-center justify-between py-2.5">
                  <span>{p.label} {linked && <Badge color="green">linked</Badge>}</span>
                  <Button tone="dark" variant="outline" className="h-8" onClick={() => {
                    save({ providers: linked ? me.providers.filter((x) => x !== p.id) : [...me.providers, p.id] });
                    log({ kind: linked ? "action" : "api", name: linked ? "unlink_account" : `GET /auth/${p.id}?link=1`, detail: linked ? `${p.id} removed, password still works` : "linked after the provider confirms", file: "server/modules/account" });
                  }}>{linked ? "Unlink" : "Link"}</Button>
                </li>
              );
            })}
          </ul>
        </Card>
        <Card tone="dark" className="p-5">
          <div className="flex items-center justify-between">
            <p className="font-semibold">Devices</p>
            <Button tone="dark" variant="outline" className="h-8" disabled={a.devices.length < 2} onClick={() => { set({ ...a, devices: a.devices.filter((d) => d.current) }); log({ kind: "action", name: "revoke_other_sessions", detail: "every other session row deleted", file: "server/modules/account" }); }}>Sign out other devices</Button>
          </div>
          <ul className="mt-3 divide-y divide-white/10 text-sm">
            {a.devices.map((d) => (
              <li key={d.id} className="flex items-center justify-between gap-3 py-2.5">
                <span>{d.label} <span className="text-zinc-500">· {d.where}</span> {d.current && <Badge color="violet">this device</Badge>}</span>
                {!d.current && <Button tone="dark" variant="danger" className="h-8" onClick={() => { set({ ...a, devices: a.devices.filter((x) => x.id !== d.id) }); log({ kind: "action", name: "revoke_session", detail: `{ id: ${d.id} }`, file: "server/modules/account" }); }}>Revoke</Button>}
              </li>
            ))}
          </ul>
        </Card>
      </div>
    </>
  );
}

export function AdminUsers({ a, set }: Props) {
  const { log } = useDemo();
  const me = current(a)!;
  return (
    <>
      <PageTitle title="Users" sub="Behind the signed_in and admin guards." />
      <div className="mb-4 grid grid-cols-3 gap-3">
        {[["Users", a.users.length], ["Verified", a.users.filter((u) => u.verified).length], ["Admins", a.users.filter((u) => u.role === "admin").length]].map(([k, v]) => (
          <Card key={k} tone="dark" className="p-4"><p className="text-sm text-zinc-400">{k}</p><p className="mt-1 text-2xl font-semibold">{v}</p></Card>
        ))}
      </div>
      <Card tone="dark" className="divide-y divide-white/10">
        {a.users.map((u) => (
          <div key={u.email} className="flex flex-wrap items-center gap-3 px-4 py-3 text-sm">
            <span className="grid size-8 place-items-center rounded-full bg-white/10 text-xs">{initials(u.name)}</span>
            <span className="min-w-0 flex-1"><span className="block">{u.name}</span><span className="block text-zinc-500">{u.email}</span></span>
            {!u.verified && <Badge color="amber">unverified</Badge>}
            <Badge color={u.role === "admin" ? "violet" : "gray"}>{u.role}</Badge>
            {u.email !== me.email && (
              <Button tone="dark" variant="outline" className="h-8" onClick={() => {
                const role = u.role === "admin" ? "user" : "admin";
                set({ ...a, users: a.users.map((x) => (x.email === u.email ? { ...x, role } : x)) });
                log({ kind: "action", name: "set_user_role", detail: `{ email: "${u.email}", role: "${role}" }`, file: "server/modules/admin" });
              }}>{u.role === "admin" ? "Make user" : "Make admin"}</Button>
            )}
          </div>
        ))}
      </Card>
    </>
  );
}
