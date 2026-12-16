import { useState } from "react";

const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;");

/** Small token colouring for the two code samples on the page. */
export function highlight(src: string, k: string, s: string) {
  return esc(src).replace(
    /("[^"\n]*")|(#\[[^\]]*\])|\b(async|fn|import|export|default|function|return|from|type|await)\b/g,
    (_m, q, a, w) => (q ? `<span class="${s}">${q}</span>` : `<span class="${k}">${a || w}</span>`),
  );
}

export const RUST = `#[loader("/")]
async fn home(ctx: Ctx) -> Result<Vec<Todo>> {
    ctx.state::<Db>().todos().await
}

#[action]
async fn add_todo(ctx: Ctx, input: NewTodo) -> Result<Todo> {
    ctx.state::<Db>().insert(input.title).await
}`;

export const TSX = `import { addTodo, type PageProps } from "@volt/api";
import Form from "volt-rs/form";

export default function Home({ data }: PageProps<"/">) {
  return (
    <Form action={addTodo}>
      <input name="title" required />
      <ul>{data.map((t) => <li key={t.id}>{t.title}</li>)}</ul>
    </Form>
  );
}`;

export function CopyCommand({ className = "", cmd = "npm create volt-rs@latest my-app" }) {
  const [done, setDone] = useState(false);
  return (
    <button
      type="button"
      className={className}
      onClick={async () => {
        try { await navigator.clipboard.writeText(cmd); setDone(true); } catch { setDone(false); }
      }}
    >
      <code className="min-w-0 overflow-x-auto whitespace-nowrap text-xs sm:text-sm">{cmd}</code>
      <span className="shrink-0 opacity-60">{done ? "Copied" : "Copy"}</span>
    </button>
  );
}

/** A plain "Copy" button for a longer block of text. */
export function CopyButton({ text, className = "" }: { text: string; className?: string }) {
  const [done, setDone] = useState(false);
  return (
    <button
      type="button"
      className={className}
      onClick={async () => {
        try { await navigator.clipboard.writeText(text); setDone(true); setTimeout(() => setDone(false), 1500); } catch { setDone(false); }
      }}
    >
      {done ? "Copied" : "Copy"}
    </button>
  );
}
