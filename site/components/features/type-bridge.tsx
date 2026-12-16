"use client";

import { useState } from "react";

import { Panel } from "./frame";

const TYPES: Record<string, string> = {
  String: "string",
  u32: "number",
  i64: "number",
  f64: "number",
  bool: "boolean",
  "Option<String>": "string | null",
  "Vec<String>": "string[]",
  Status: '"draft" | "published"',
};

type Field = { name: string; type: keyof typeof TYPES };
const camel = (s: string) => s.replace(/_([a-z])/g, (_m, c: string) => c.toUpperCase());
const tok = (s: string, c: string) => <span className={c}>{s}</span>;

/** Edit a Rust struct and watch the TypeScript that `volt sdk` generates for it. */
export function TypeBridge() {
  const [fields, setFields] = useState<Field[]>([
    { name: "title", type: "String" },
    { name: "body", type: "String" },
    { name: "status", type: "Status" },
    { name: "cover_url", type: "Option<String>" },
  ]);
  const [renameAll, setRenameAll] = useState(true);
  const tsName = (n: string) => (renameAll ? camel(n) : n);
  const set = (i: number, patch: Partial<Field>) => setFields(fields.map((f, n) => (n === i ? { ...f, ...patch } : f)));
  const valid = (n: string) => /^[a-z_][a-z0-9_]*$/.test(n);

  return (
    <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
      <Panel title="server/posts.rs" right={<label className="flex items-center gap-2 text-white/60"><input type="checkbox" checked={renameAll} onChange={(e) => setRenameAll(e.target.checked)} className="accent-[#ffd60a]" />rename_all = &quot;camelCase&quot;</label>}>
        <div className="p-4 font-mono text-[13px] leading-7">
          <div className="text-white/45">#[model]{renameAll && <><br />#[serde(rename_all = &quot;camelCase&quot;)]</>}</div>
          <div>{tok("pub struct ", "text-volt")}NewPost {"{"}</div>
          {fields.map((f, i) => (
            <div key={i} className="group flex items-center gap-1 pl-2 sm:pl-4">
              {tok("pub ", "text-volt")}
              <input value={f.name} onChange={(e) => set(i, { name: e.target.value.toLowerCase() })} aria-label={`Field ${i + 1} name`} className={`w-20 min-w-0 rounded bg-white/5 sm:w-32 px-1.5 text-white outline-none focus:ring-1 focus:ring-volt ${valid(f.name) ? "" : "ring-1 ring-red-400"}`} />
              <span className="text-white/40">:</span>
              <select value={f.type} onChange={(e) => set(i, { type: e.target.value as Field["type"] })} aria-label={`Field ${i + 1} type`} className="min-w-0 rounded bg-white/5 px-1 text-emerald-300 outline-none focus:ring-1 focus:ring-volt">
                {Object.keys(TYPES).map((t) => <option key={t} value={t} className="bg-black">{t}</option>)}
              </select>
              <span className="text-white/40">,</span>
              <button type="button" onClick={() => setFields(fields.filter((_, n) => n !== i))} className="ml-1 text-white/30 hover:text-red-400" aria-label={`Remove ${f.name}`}>×</button>
            </div>
          ))}
          <div>{"}"}</div>
          <button type="button" onClick={() => setFields([...fields, { name: `field_${fields.length + 1}`, type: "String" }])} className="mt-3 rounded-full border border-white/15 px-3 text-xs text-white/70 hover:border-white/40">+ field</button>
          <div className="mt-5 text-white/45">#[action]</div>
          <div>{tok("async fn ", "text-volt")}create_post(ctx: Ctx, input: NewPost) -&gt; Result&lt;Post&gt;</div>
        </div>
      </Panel>
      <Panel title=".volt/types/api.ts (generated)">
        <div className="p-4 font-mono text-[13px] leading-7">
          {fields.some((f) => f.type === "Status") && (
            <div className="mb-3">{tok("export type ", "text-volt")}Status = {tok('"draft" | "published"', "text-emerald-300")};</div>
          )}
          <div>{tok("export interface ", "text-volt")}NewPost {"{"}</div>
          {fields.map((f, i) => (
            <div key={i} className="pl-4">
              <span className={valid(f.name) ? "" : "text-red-400"}>{tsName(f.name) || "?"}</span>: {tok(TYPES[f.type], "text-emerald-300")};
            </div>
          ))}
          <div>{"}"}</div>
          <div className="mt-5">{tok("export function ", "text-volt")}createPost(input: NewPost): Promise&lt;Post&gt;;</div>
          <div className="mt-5 text-white/40">{"// app/posts/new/page.tsx"}</div>
          <div>{tok("import ", "text-volt")}{"{ createPost }"} {tok("from ", "text-volt")}{tok('"@volt/api"', "text-emerald-300")};</div>
          <div>await createPost({"{ "}{fields.map((f) => `${tsName(f.name)}: …`).join(", ")}{" }"});</div>
        </div>
        <p className="border-t border-white/10 px-4 py-3 text-xs text-white/45">Rename a field on the left: every call site that still uses the old name stops compiling.</p>
      </Panel>
    </div>
  );
}
