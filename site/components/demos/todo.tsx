"use client";

import { useState } from "react";

import { DemoFrame, DLink, type ServerEvent, useDemo } from "@/components/demo/kit";
import { Button, Card, Input } from "@/components/demo/ui";

type Todo = { id: number; title: string; done: boolean };
const SEED: Todo[] = [
  { id: 1, title: "Install volt", done: true },
  { id: 2, title: "Write a server action", done: false },
  { id: 3, title: "Ship it", done: false },
];

function Shell({ name, children }: { name: string; children: React.ReactNode }) {
  return (
    <>
      <header className="border-b border-zinc-200">
        <nav className="mx-auto flex h-14 max-w-3xl items-center gap-6 px-6 text-sm">
          <DLink to="/" className="font-semibold">⚡ {name}</DLink>
          <DLink to="/about" className="text-zinc-500 hover:text-zinc-900">About</DLink>
        </nav>
      </header>
      <main className="mx-auto max-w-3xl px-6 py-10">{children}</main>
    </>
  );
}

function Home({ todos, setTodos }: { todos: Todo[]; setTodos: (t: Todo[]) => void }) {
  const { log } = useDemo();
  const [title, setTitle] = useState("");
  const done = todos.filter((t) => t.done).length;
  const add = () => {
    const t = title.trim();
    if (!t) return;
    setTodos([...todos, { id: Date.now(), title: t, done: false }]);
    setTitle("");
    log(
      { kind: "action", name: "add_todo", detail: `{ title: "${t}" }`, file: "server/main.rs" },
      { kind: "loader", name: 'home  #[loader("/")]', detail: `revalidated, ${todos.length + 1} todos`, file: "server/main.rs" },
    );
  };
  return (
    <Shell name="my-app">
      <h2 className="text-3xl font-bold tracking-tight">React on a Rust server</h2>
      <p className="mt-2 text-zinc-500">The list below came from a Rust loader and was rendered to HTML by React inside the Rust process. Every change runs a Rust server action.</p>
      <Card className="mt-8 p-6">
        <p className="font-semibold">Todos</p>
        <p className="text-sm text-zinc-500">{done} of {todos.length} done</p>
        <form className="mt-5 flex gap-2" onSubmit={(e) => { e.preventDefault(); add(); }}>
          <Input value={title} onChange={(e) => setTitle(e.target.value)} placeholder="What needs doing?" aria-label="New todo" />
          <Button type="submit">+ Add</Button>
        </form>
        <ul className="mt-4 divide-y divide-zinc-200 rounded-lg border border-zinc-200">
          {todos.map((t) => (
            <li key={t.id}>
              <label className="flex cursor-pointer items-center gap-3 px-3 py-2.5 text-sm">
                <input
                  type="checkbox"
                  className="size-4 accent-zinc-900"
                  checked={t.done}
                  onChange={() => {
                    setTodos(todos.map((x) => (x.id === t.id ? { ...x, done: !x.done } : x)));
                    log({ kind: "action", name: "toggle_todo", detail: `{ id: ${t.id} }`, file: "server/main.rs" });
                  }}
                />
                <span className={t.done ? "text-zinc-400 line-through" : ""}>{t.title}</span>
              </label>
            </li>
          ))}
        </ul>
      </Card>
    </Shell>
  );
}

function About({ name, text }: { name: string; text: string }) {
  return (
    <Shell name={name}>
      <h2 className="text-3xl font-bold tracking-tight">About</h2>
      <p className="mt-2 text-zinc-500">{text}</p>
    </Shell>
  );
}

const enter = (path: string): ServerEvent[] =>
  path === "/"
    ? [{ kind: "loader", name: 'home  #[loader("/")]', detail: "reads the todo store", file: "server/main.rs" }]
    : [{ kind: "cache", name: "/about", detail: "prerendered at build, served from memory" }];

/** The `default` template: a todo list fed by a Rust loader and changed by actions. */
export default function TodoDemo({ height }: { height?: string }) {
  const [todos, setTodos] = useState(SEED);
  return (
    <DemoFrame
      app="default"
      start="/"
      height={height}
      onNavigate={enter}
      render={(p) => (p === "/about" ? <About name="my-app" text="A static page: no loader, so volt build prerendered it and the server answers from memory." /> : <Home todos={todos} setTodos={setTodos} />)}
    />
  );
}

/** The `web` template: the same pages without a Rust server. */
export function WebDemo() {
  const [n, setN] = useState(0);
  return (
    <DemoFrame
      app="web"
      start="/"
      onNavigate={(p) => [{ kind: "cache", name: p, detail: "static HTML from volt export, any static host" }]}
      render={(p) =>
        p === "/about" ? (
          <About name="my-app" text="Exported with volt export: plain files, no server. Add Cargo.toml and server/main.rs when you need Rust loaders." />
        ) : (
          <Shell name="my-app">
            <h2 className="text-3xl font-bold tracking-tight">React, served by Rust</h2>
            <p className="mt-2 text-zinc-500">This page was rendered on the server and hydrated in the browser.</p>
            <Card className="mt-8 p-6">
              <p className="font-semibold">Counter</p>
              <p className="text-sm text-zinc-500">Client state after hydration.</p>
              <div className="mt-5 flex items-center gap-6">
                <Button variant="outline" onClick={() => setN(n - 1)} aria-label="Decrement">−</Button>
                <span className="w-8 text-center text-2xl font-semibold tabular-nums">{n}</span>
                <Button variant="outline" onClick={() => setN(n + 1)} aria-label="Increment">+</Button>
              </div>
            </Card>
          </Shell>
        )
      }
    />
  );
}
