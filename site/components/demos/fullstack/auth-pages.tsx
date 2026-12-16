import { type ReactNode, useState } from "react";

import { DLink, useDemo } from "@/components/demo/kit";
import { Button, Card, Input, Label, Mark } from "@/components/demo/ui";
import { type Accounts, PROVIDERS, type Provider, signIn } from "./state";

type Props = { brand: string; a: Accounts; set: (a: Accounts) => void; next: string };

function Frame({ brand, children }: { brand: string; children: ReactNode }) {
  return (
    <div className="grid min-h-[640px] @4xl:grid-cols-2">
      <div className="flex flex-col p-6 @3xl:p-10">
        <DLink to="/"><Mark name={brand} /></DLink>
        <div className="my-auto w-full max-w-sm self-center py-10">{children}</div>
      </div>
      <div className="relative hidden overflow-hidden bg-[radial-gradient(120%_90%_at_80%_0%,#8b5cf6,#4c1d95_45%,#09090b)] @4xl:block">
        <blockquote className="absolute inset-x-10 bottom-10 text-xl leading-snug font-medium text-white">
          “We moved sign-in, sessions and the admin area to this starter and shipped the product in a week.”
          <footer className="mt-3 text-sm font-normal text-white/60">Replace this quote with your own customer.</footer>
        </blockquote>
      </div>
    </div>
  );
}

export function SignIn({ brand, a, set, next }: Props) {
  const { go, log } = useDemo();
  const [email, setEmail] = useState("ada@example.com");
  const [password, setPassword] = useState("volt-demo");
  const [error, setError] = useState("");
  const submit = () => {
    const u = a.users.find((x) => x.email === email.trim().toLowerCase());
    if (!u || u.password !== password) {
      setError("Wrong email or password.");
      log({ kind: "action", name: "sign_in", detail: "refused, counted by the rate limiter", file: "server/modules/auth" });
      return;
    }
    set(signIn(a, u.email));
    log({ kind: "action", name: "sign_in", detail: "Argon2 verify, session row created", file: "server/modules/auth" });
    go(next);
  };
  return (
    <Frame brand={brand}>
      <h1 className="text-2xl font-semibold tracking-tight">Welcome back</h1>
      <p className="mt-1 text-sm text-zinc-400">The demo account is filled in. Sign in, or try a provider.</p>
      <div className="mt-6 grid grid-cols-3 gap-2">
        {PROVIDERS.map((p) => (
          <Button key={p.id} tone="dark" variant="outline" onClick={() => { log({ kind: "api", name: `GET /auth/${p.id}`, detail: "PKCE verifier in a cookie, redirect to the provider", file: "server/modules/auth/oauth" }); go(`/oauth/${p.id}?next=${next}`); }}>
            {p.label}
          </Button>
        ))}
      </div>
      <p className="my-5 text-center text-xs text-zinc-500">or with email</p>
      <form className="space-y-4" onSubmit={(e) => { e.preventDefault(); submit(); }}>
        <div><Label htmlFor="fs-email">Email</Label><Input tone="dark" id="fs-email" value={email} onChange={(e) => setEmail(e.target.value)} /></div>
        <div><Label htmlFor="fs-pass">Password</Label><Input tone="dark" id="fs-pass" type="password" value={password} onChange={(e) => setPassword(e.target.value)} /></div>
        {error && <p className="text-sm text-red-400">{error}</p>}
        <Button tone="dark" type="submit" className="w-full">Sign in</Button>
      </form>
      <p className="mt-4 text-sm text-zinc-400">No account yet? <DLink to={`/sign-up?next=${next}`} className="text-white underline">Create one</DLink></p>
    </Frame>
  );
}

export function SignUp({ brand, a, set, next }: Props) {
  const { go, log } = useDemo();
  const [f, setF] = useState({ name: "", email: "", password: "" });
  const [error, setError] = useState("");
  const submit = () => {
    const email = f.email.trim().toLowerCase();
    if (!f.name.trim() || !/^\S+@\S+\.\S+$/.test(email) || f.password.length < 8) return setError("Enter your name, an email address and a password of 8 or more characters.");
    if (a.users.some((u) => u.email === email)) return setError("An account with this email already exists.");
    const token = Math.random().toString(16).slice(2, 10);
    const next2 = signIn({ ...a, users: [...a.users, { name: f.name.trim(), email, role: "user", verified: false, providers: [], password: f.password }], mail: [{ to: email, subject: "Confirm your email", link: `/verify-email?token=${token}` }, ...a.mail] }, email);
    set(next2);
    log(
      { kind: "action", name: "sign_up", detail: "user row, Argon2 hash, session", file: "server/modules/auth" },
      { kind: "mail", name: "Confirm your email", detail: `to ${email}, link valid 24 h`, file: "server/modules/mail" },
    );
    go(next);
  };
  return (
    <Frame brand={brand}>
      <h1 className="text-2xl font-semibold tracking-tight">Create an account</h1>
      <p className="mt-1 text-sm text-zinc-400">A confirmation email goes out right away; in the demo it lands in the inbox on the dashboard.</p>
      <form className="mt-6 space-y-4" onSubmit={(e) => { e.preventDefault(); submit(); }}>
        {(["name", "email", "password"] as const).map((k) => (
          <div key={k}><Label htmlFor={`fs-${k}`}>{k[0].toUpperCase() + k.slice(1)}</Label><Input tone="dark" id={`fs-${k}`} type={k === "password" ? "password" : "text"} value={f[k]} onChange={(e) => setF({ ...f, [k]: e.target.value })} /></div>
        ))}
        {error && <p className="text-sm text-red-400">{error}</p>}
        <Button tone="dark" type="submit" className="w-full">Create account</Button>
      </form>
      <p className="mt-4 text-sm text-zinc-400">Have an account? <DLink to={`/sign-in?next=${next}`} className="text-white underline">Sign in</DLink></p>
    </Frame>
  );
}

/** Stand-in for the provider's own consent screen. */
export function OAuthConsent({ brand, a, set, next, provider }: Props & { provider: Provider }) {
  const { go, log } = useDemo();
  const label = PROVIDERS.find((p) => p.id === provider)!.label;
  return (
    <div className="grid min-h-[640px] place-items-center bg-zinc-100 p-6 text-zinc-900">
      <Card className="w-full max-w-sm p-6 text-center">
        <p className="text-sm text-zinc-500">{label}</p>
        <h1 className="mt-2 text-xl font-semibold">Authorize {brand}</h1>
        <p className="mt-2 text-sm text-zinc-500">{brand} wants your name and email address. This page stands in for {label}&apos;s own.</p>
        <div className="mt-6 grid gap-2">
          <Button onClick={() => {
            const u = a.users.find((x) => x.providers.includes(provider)) ?? a.users[0];
            set(signIn(a, u.email));
            log({ kind: "api", name: `GET /auth/${provider}/callback`, detail: "code + PKCE verifier exchanged, account linked by verified email", file: "server/modules/auth/oauth" });
            go(next);
          }}>Authorize</Button>
          <Button variant="ghost" onClick={() => go("/sign-in")}>Cancel</Button>
        </div>
      </Card>
    </div>
  );
}
