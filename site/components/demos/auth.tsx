"use client";

import { type ReactNode, useState } from "react";

import { DemoFrame, DLink, parsePath, type ServerEvent, useDemo } from "@/components/demo/kit";
import { Badge, Button, Card, Input, Label } from "@/components/demo/ui";

type User = { email: string; name: string; password: string; admin: boolean };
type Session = { id: number; device: string; current: boolean };
type State = { users: User[]; me: User | null; sessions: Session[] };

function Shell({ s, children }: { s: State; children: ReactNode }) {
  return (
    <>
      <header className="border-b border-zinc-200">
        <nav className="mx-auto flex h-14 max-w-3xl items-center gap-6 px-6 text-sm">
          <DLink to="/" className="font-semibold">⚡ auth</DLink>
          <DLink to="/dashboard" className="text-zinc-500 hover:text-zinc-900">Dashboard</DLink>
          <DLink to="/admin" className="text-zinc-500 hover:text-zinc-900">Admin</DLink>
          <span className="ml-auto text-zinc-500">{s.me ? s.me.email : <DLink to="/sign-in" className="hover:text-zinc-900">Sign in</DLink>}</span>
        </nav>
      </header>
      <main className="mx-auto max-w-3xl px-6 py-10">{children}</main>
    </>
  );
}

function AuthForm({ mode, s, set, next }: { mode: "in" | "up"; s: State; set: (s: State) => void; next: string }) {
  const { go, log } = useDemo();
  const [f, setF] = useState({ name: "", email: "", password: "" });
  const [err, setErr] = useState<Record<string, string>>({});
  const submit = () => {
    const e: Record<string, string> = {};
    if (mode === "up" && !f.name.trim()) e.name = "Enter your name.";
    if (!/^\S+@\S+\.\S+$/.test(f.email)) e.email = "Enter a valid email address.";
    if (f.password.length < 8) e.password = "Use at least 8 characters.";
    const found = s.users.find((u) => u.email === f.email.toLowerCase());
    if (!e.email && mode === "up" && found) e.email = "An account with this email already exists.";
    if (!e.email && !e.password && mode === "in" && (!found || found.password !== f.password)) e.password = "Wrong email or password.";
    setErr(e);
    const name = mode === "up" ? "sign_up" : "sign_in";
    if (Object.keys(e).length) {
      log({ kind: "action", name, detail: `400 with field errors: ${Object.keys(e).join(", ")}`, file: "server/auth/actions.rs" });
      return;
    }
    const user = found ?? { email: f.email.toLowerCase(), name: f.name, password: f.password, admin: s.users.length === 0 };
    set({ users: found ? s.users : [...s.users, user], me: user, sessions: [{ id: Date.now(), device: "Chrome on this computer", current: true }, ...s.sessions.filter((x) => !x.current)] });
    log(
      { kind: "action", name, detail: mode === "up" ? `Argon2 hash on a blocking thread${user.admin ? ", first user is admin" : ""}` : "password verified", file: "server/auth/users.rs" },
      { kind: "action", name: "session created", detail: "id in a private cookie (ChaCha20-Poly1305)", file: "server/auth/sessions.rs" },
    );
    go(next);
  };
  const field = (k: "name" | "email" | "password", label: string, type = "text") => (
    <div>
      <Label htmlFor={`a-${k}`}>{label}</Label>
      <Input id={`a-${k}`} type={type} value={f[k]} onChange={(e) => setF({ ...f, [k]: e.target.value })} aria-invalid={!!err[k]} className={err[k] ? "border-red-400" : ""} />
      {err[k] && <p className="mt-1 text-sm text-red-600">{err[k]}</p>}
    </div>
  );
  return (
    <Shell s={s}>
      <Card className="mx-auto max-w-sm p-6">
        <p className="font-semibold">{mode === "in" ? "Sign in" : "Create an account"}</p>
        <p className="text-sm text-zinc-500">{mode === "in" ? "Welcome back." : s.users.length === 0 ? "The first account becomes the admin." : "Accounts after the first are regular users."}</p>
        <form className="mt-5 space-y-4" onSubmit={(e) => { e.preventDefault(); submit(); }} noValidate>
          {mode === "up" && field("name", "Name")}
          {field("email", "Email", "email")}
          {field("password", "Password", "password")}
          <Button type="submit" className="w-full">{mode === "in" ? "Sign in" : "Create account"}</Button>
        </form>
        <p className="mt-4 text-sm text-zinc-500">
          {mode === "in" ? <>No account yet? <DLink to={`/sign-up?next=${next}`} className="text-zinc-900 underline">Create one</DLink></> : <>Have an account? <DLink to={`/sign-in?next=${next}`} className="text-zinc-900 underline">Sign in</DLink></>}
        </p>
      </Card>
    </Shell>
  );
}

function Page({ full, s, set }: { full: string; s: State; set: (s: State) => void }) {
  const { go, log } = useDemo();
  const { path, query } = parsePath(full);
  const next = query.get("next") ?? "/dashboard";
  if (path === "/sign-in" || path === "/sign-up") return <AuthForm key={path} mode={path === "/sign-in" ? "in" : "up"} s={s} set={set} next={next} />;
  if (path === "/admin" && s.me && !s.me.admin) {
    return (
      <Shell s={s}>
        <p className="font-mono text-sm text-zinc-500">403</p>
        <h1 className="mt-2 text-3xl font-bold tracking-tight">Admins only</h1>
        <p className="mt-2 text-zinc-500">The admin guard refused the loader, so volt rendered app/forbidden.tsx with status 403.</p>
      </Shell>
    );
  }
  if (path === "/admin" && s.me) {
    return (
      <Shell s={s}>
        <h1 className="text-3xl font-bold tracking-tight">Admin</h1>
        <p className="mt-2 text-zinc-500">Every account, as the admin loader returns it.</p>
        <Card className="mt-6 divide-y divide-zinc-200">
          {s.users.map((u) => (
            <div key={u.email} className="flex items-center justify-between px-4 py-3 text-sm">
              <span><span className="font-medium">{u.name}</span> <span className="text-zinc-500">{u.email}</span></span>
              <Badge color={u.admin ? "paid" : "refunded"}>{u.admin ? "admin" : "user"}</Badge>
            </div>
          ))}
        </Card>
      </Shell>
    );
  }
  if (path === "/dashboard" && s.me) {
    return (
      <Shell s={s}>
        <h1 className="text-3xl font-bold tracking-tight">Hello, {s.me.name || s.me.email}</h1>
        <p className="mt-2 text-zinc-500">This page's loader runs behind the signed_in guard.</p>
        <Card className="mt-6 p-5">
          <p className="font-semibold">Your sessions</p>
          <p className="text-sm text-zinc-500">Each device has its own session, stored on the server.</p>
          <ul className="mt-4 divide-y divide-zinc-200 rounded-lg border border-zinc-200">
            {s.sessions.map((x) => (
              <li key={x.id} className="flex items-center justify-between px-3 py-2.5 text-sm">
                <span>{x.device} {x.current && <Badge color="paid">this device</Badge>}</span>
                {!x.current && (
                  <Button variant="danger" className="h-8" onClick={() => { set({ ...s, sessions: s.sessions.filter((y) => y.id !== x.id) }); log({ kind: "action", name: "revoke_session", detail: `{ id: ${x.id} }`, file: "server/auth/actions.rs" }); }}>
                    Revoke
                  </Button>
                )}
              </li>
            ))}
          </ul>
        </Card>
        <Button variant="outline" className="mt-6" onClick={() => { set({ ...s, me: null }); log({ kind: "action", name: "sign_out", detail: "session deleted, cookie cleared", file: "server/auth/actions.rs" }); go("/"); }}>
          Sign out
        </Button>
      </Shell>
    );
  }
  return (
    <Shell s={s}>
      <h1 className="text-3xl font-bold tracking-tight">Accounts on a Rust server</h1>
      <p className="mt-2 text-zinc-500">Create an account, then sign out and create a second one: the second account gets a 403 on the admin page.</p>
      <div className="mt-6 flex gap-3">
        <Button onClick={() => go(s.me ? "/dashboard" : "/sign-up")}>{s.me ? "Open the dashboard" : "Create an account"}</Button>
        <Button variant="outline" onClick={() => go("/admin")}>Try the admin page</Button>
      </div>
    </Shell>
  );
}

/** The `auth` template: sign-up, sessions, guards and the 401/403 pages. */
export default function AuthDemo() {
  const [s, set] = useState<State>({ users: [], me: null, sessions: [{ id: 1, device: "Firefox on a phone", current: false }] });
  const enter = (full: string): ServerEvent[] => {
    const { path } = parsePath(full);
    if ((path === "/dashboard" || path === "/admin") && !s.me) return [{ kind: "middleware", name: "middleware.ts", detail: `no session cookie, redirect to /sign-in?next=${path}`, file: "middleware.ts" }];
    if (path === "/admin") return [{ kind: "guard", name: "signed_in, admin", detail: s.me?.admin ? "passed" : "admin refused: Error::forbidden", file: "server/auth/guards.rs" }];
    if (path === "/dashboard") return [{ kind: "guard", name: "signed_in", detail: "passed" }, { kind: "loader", name: "dashboard", detail: "user and sessions", file: "server/account/mod.rs" }];
    return [];
  };
  return (
    <DemoFrame
      app="auth"
      start="/"
      onNavigate={enter}
      render={(full) => {
        const { path } = parsePath(full);
        if ((path === "/dashboard" || path === "/admin") && !s.me) return <AuthForm mode="in" s={s} set={set} next={path} />;
        return <Page full={full} s={s} set={set} />;
      }}
    />
  );
}
