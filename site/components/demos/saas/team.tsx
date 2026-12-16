import { useState } from "react";

import { DLink, useDemo } from "@/components/demo/kit";
import { Badge, Button, Card, Input, Label } from "@/components/demo/ui";
import { initials } from "../fullstack/state";
import { PageTitle } from "../fullstack/shell";
import { PLANS, type Role, type Team } from "./data";

export function Tabs({ team, tab }: { team: Team; tab: "members" | "billing" }) {
  const base = `/teams/${team.slug}`;
  return (
    <div className="mb-6 flex gap-1 border-b border-white/10 text-sm">
      {([["members", base, "Members"], ["billing", `${base}/billing`, "Billing"]] as const).map(([id, href, label]) => (
        <DLink key={id} to={href} className={`-mb-px border-b-2 px-3 py-2 ${tab === id ? "border-violet-400 text-white" : "border-transparent text-zinc-400 hover:text-white"}`}>{label}</DLink>
      ))}
    </div>
  );
}

export function Members({ team, set }: { team: Team; set: (t: Team) => void }) {
  const { log, go } = useDemo();
  const plan = PLANS.find((p) => p.id === team.plan)!;
  const used = team.members.length + team.invites.length;
  const [email, setEmail] = useState("");
  const [role, setRole] = useState<Role>("member");
  const [error, setError] = useState("");
  const invite = () => {
    const e = email.trim().toLowerCase();
    if (!/^\S+@\S+\.\S+$/.test(e)) return setError("Enter an email address.");
    if (used >= plan.seats) {
      log({ kind: "action", name: "invite_member", detail: `refused: ${plan.name} has ${plan.seats} seats`, file: "server/modules/teams" });
      return setError(`All ${plan.seats} seats of the ${plan.name} plan are taken. Upgrade to invite more people.`);
    }
    set({ ...team, invites: [...team.invites, { email: e, role }] });
    setEmail("");
    setError("");
    log(
      { kind: "action", name: "invite_member", detail: `{ email: "${e}", role: "${role}" }, seat check passed`, file: "server/modules/teams" },
      { kind: "mail", name: "You're invited to Acme Inc", detail: `to ${e}, link valid 7 days` },
    );
  };
  return (
    <>
      <PageTitle title={team.name} sub={`/teams/${team.slug}`} right={<Badge color="violet">{plan.name} plan</Badge>} />
      <Tabs team={team} tab="members" />
      <div className="space-y-4">
        <Card tone="dark" className="p-5">
          <div className="flex items-center justify-between"><p className="font-semibold">Members</p><span className="text-sm text-zinc-400">{used} of {plan.seats} seats</span></div>
          <ul className="mt-3 divide-y divide-white/10 text-sm">
            {team.members.map((m) => (
              <li key={m.email} className="flex flex-wrap items-center gap-3 py-2.5">
                <span className="grid size-8 place-items-center rounded-full bg-white/10 text-xs">{initials(m.name)}</span>
                <span className="min-w-0 flex-1"><span className="block">{m.name}{m.role === "owner" && " (you)"}</span><span className="block text-zinc-500">{m.email}</span></span>
                <Badge color={m.role === "owner" ? "violet" : "gray"}>{m.role}</Badge>
                {m.role !== "owner" && (
                  <>
                    <Button tone="dark" variant="ghost" className="h-8" onClick={() => { const r: Role = m.role === "admin" ? "member" : "admin"; set({ ...team, members: team.members.map((x) => (x.email === m.email ? { ...x, role: r } : x)) }); log({ kind: "action", name: "set_member_role", detail: `${m.email} → ${r}` }); }}>
                      Make {m.role === "admin" ? "member" : "admin"}
                    </Button>
                    <Button tone="dark" variant="danger" className="h-8" onClick={() => { set({ ...team, members: team.members.filter((x) => x.email !== m.email) }); log({ kind: "action", name: "remove_member", detail: m.email }); }}>Remove</Button>
                  </>
                )}
              </li>
            ))}
          </ul>
        </Card>
        <Card tone="dark" className="p-5">
          <p className="font-semibold">Invite people</p>
          <p className="text-sm text-zinc-400">Pending invitations count as seats until they expire.</p>
          <form className="mt-4 grid gap-3 @2xl:grid-cols-[1fr_140px_auto] @2xl:items-end" onSubmit={(e) => { e.preventDefault(); invite(); }}>
            <div><Label htmlFor="ss-email">Email</Label><Input tone="dark" id="ss-email" value={email} onChange={(e) => setEmail(e.target.value)} placeholder="grace@example.com" /></div>
            <div>
              <Label htmlFor="ss-role">Role</Label>
              <select id="ss-role" value={role} onChange={(e) => setRole(e.target.value as Role)} className="h-9 w-full rounded-md border border-white/15 bg-white/[.04] px-2 text-sm">
                <option value="member">Member</option><option value="admin">Admin</option>
              </select>
            </div>
            <Button tone="dark" type="submit">Send invite</Button>
          </form>
          {error && <p className="mt-3 text-sm text-amber-300">{error} {used >= plan.seats && <button type="button" className="underline" onClick={() => go(`/teams/${team.slug}/billing`)}>See plans</button>}</p>}
          {team.invites.length > 0 && (
            <ul className="mt-4 divide-y divide-white/10 border-t border-white/10 text-sm">
              {team.invites.map((i) => (
                <li key={i.email} className="flex items-center gap-3 py-2.5">
                  <span className="flex-1">{i.email} <span className="text-zinc-500">· {i.role} · pending</span></span>
                  <Button tone="dark" variant="ghost" className="h-8" onClick={() => {
                    set({ ...team, invites: team.invites.filter((x) => x.email !== i.email), members: [...team.members, { name: i.email.split("@")[0].replace(/^./, (c) => c.toUpperCase()), email: i.email, role: i.role }] });
                    log({ kind: "action", name: "accept_invitation", detail: `${i.email} joined as ${i.role}` });
                  }}>Accept as them</Button>
                  <Button tone="dark" variant="danger" className="h-8" onClick={() => { set({ ...team, invites: team.invites.filter((x) => x.email !== i.email) }); log({ kind: "action", name: "revoke_invitation", detail: i.email }); }}>Revoke</Button>
                </li>
              ))}
            </ul>
          )}
        </Card>
      </div>
    </>
  );
}
