import { Section } from "@/components/site/page-hero";

export type Extracted = {
  extends: string | null;
  options: Record<string, { choices: string[]; default: string }>;
  features: { feature: string; where: string }[];
  env: { head: string[]; rows: string[][] } | null;
  tree: string;
};

const cell = "[&_code]:font-mono [&_code]:text-[12.5px] [&_code]:text-volt-soft";

/** A README table; below `sm` each row becomes a block so long file paths keep the full width. */
function Table({ head, rows }: { head: string[]; rows: string[][] }) {
  return (
    <div className="overflow-x-auto rounded-2xl border border-white/10">
      <table className="w-full text-sm max-sm:block">
        <thead className="bg-white/[.04] text-left max-sm:hidden"><tr>{head.map((h) => <th key={h} className="px-5 py-3 font-medium">{h}</th>)}</tr></thead>
        <tbody className={`divide-y divide-white/[.07] align-top max-sm:block ${cell}`}>
          {rows.map((r) => (
            <tr key={r[0]} className="max-sm:block max-sm:py-2">
              {r.map((c, i) => <td key={i} className={`px-5 py-3 max-sm:block max-sm:py-1 ${i ? "text-white/55" : "text-white/80"}`} dangerouslySetInnerHTML={{ __html: c }} />)}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** The project layout as the README draws it, or the template's files when it has no drawing. */
function Tree({ text }: { text: string }) {
  return (
    <pre className="overflow-x-auto rounded-2xl border border-white/10 bg-white/[.03] p-5 font-mono text-[13px] leading-6 md:columns-2 md:gap-10 [&>span]:break-inside-avoid">
      {text.split("\n").map((line, i) => {
        const [, path, note] = line.match(/^(.*?\S)(?:\s{2,}(.*))?$/) ?? [null, line, ""];
        return (
          <span key={i} className="block">
            <span className={path?.trimEnd().endsWith("/") ? "text-white/85" : "text-white/60"}>{path}</span>
            {note && <span className="text-white/35">{"  "}{note}</span>}
          </span>
        );
      })}
    </pre>
  );
}

/** What the scaffolded project holds: features and their files, its layout, settings and options. */
export function TemplateDetails({ extra }: { extra: Extracted }) {
  const options = Object.entries(extra.options);
  return (
    <>
      {extra.features.length > 0 ? (
        <Section title="Where everything lives" lead="From the README that comes with the project.">
          <Table head={["Feature", "Files"]} rows={extra.features.map((f) => [f.feature, f.where])} />
        </Section>
      ) : extra.tree ? (
        <Section title="What you get" lead={extra.extends ? `The files this template adds to ${extra.extends}, from its README.` : "Every file the template creates."}>
          <Tree text={extra.tree} />
        </Section>
      ) : null}
      {extra.env && (
        <Section title="Configuration" lead="Environment variables the project reads, from its README. Every one has a default for local development.">
          <Table head={extra.env.head} rows={extra.env.rows} />
        </Section>
      )}
      {options.length > 0 && (
        <Section title="Options at creation" lead="Pass them after the template name; the highlighted value is the default.">
          <div className="flex flex-wrap gap-3 font-mono text-sm">
            {options.map(([k, o]) => (
              <div key={k} className="rounded-xl border border-white/10 bg-white/[.03] px-4 py-3">
                <span className="text-white/45">--{k} </span>
                {o.choices.map((c, n) => <span key={c} className={c === o.default ? "text-volt" : "text-white/75"}>{n ? " | " : ""}{c}</span>)}
              </div>
            ))}
          </div>
        </Section>
      )}
    </>
  );
}
