// The 1200×630 share card. Every element is flex: the image renderer lays out flexbox only.
import type { Card, Visual } from "@/lib/og";

const VOLT = "#ffd60a";
const row = { display: "flex", flexDirection: "row" } as const;
const col = { display: "flex", flexDirection: "column" } as const;

function Stats({ items }: { items: [string, string, string][] }) {
  return (
    <div style={{ ...row, gap: 20 }}>
      {items.map(([value, unit, label]) => (
        <div key={label} style={{ ...col, flex: 1, padding: "26px 30px", borderRadius: 24, border: "1px solid rgba(255,255,255,0.12)", background: "rgba(255,255,255,0.04)" }}>
          <div style={{ ...row, alignItems: "flex-end", gap: 10 }}>
            <span style={{ fontSize: 64, fontWeight: 700, letterSpacing: -2, lineHeight: 1 }}>{value}</span>
            <span style={{ fontSize: 28, color: "rgba(255,255,255,0.5)", paddingBottom: 6 }}>{unit}</span>
          </div>
          <span style={{ fontSize: 24, color: "rgba(255,255,255,0.5)", marginTop: 10 }}>{label}</span>
        </div>
      ))}
    </div>
  );
}

function Bars({ rows }: { rows: [string, number, number, string, string][] }) {
  return (
    <div style={{ ...col, gap: 22 }}>
      {rows.map(([label, volt, next, vLabel, nLabel]) => {
        const max = Math.max(volt, next);
        return (
          <div key={label} style={{ ...row, alignItems: "center", gap: 24 }}>
            <span style={{ width: 230, fontSize: 26, color: "rgba(255,255,255,0.7)" }}>{label}</span>
            <div style={{ ...col, flex: 1, gap: 8 }}>
              <div style={{ ...row, alignItems: "center", gap: 14 }}>
                <div style={{ width: `${Math.max(3, (volt / max) * 100) * 4.6}px`, height: 18, borderRadius: 9, background: VOLT }} />
                <span style={{ fontSize: 24, fontWeight: 600 }}>{vLabel}</span>
              </div>
              <div style={{ ...row, alignItems: "center", gap: 14 }}>
                <div style={{ width: `${Math.max(3, (next / max) * 100) * 4.6}px`, height: 10, borderRadius: 5, background: "rgba(255,255,255,0.28)" }} />
                <span style={{ fontSize: 20, color: "rgba(255,255,255,0.45)" }}>Next.js {nLabel}</span>
              </div>
            </div>
          </div>
        );
      })}
    </div>
  );
}

function Code({ lines }: { lines: string[] }) {
  return (
    <div style={{ ...col, padding: "26px 32px", gap: 6, borderRadius: 24, border: "1px solid rgba(255,255,255,0.12)", background: "#101015" }}>
      {lines.map((l, i) => (
        <span key={i} style={{ fontSize: 26, height: l ? undefined : 14, color: l.startsWith("//") || l.startsWith("$") ? "rgba(255,255,255,0.45)" : l.startsWith("#[") ? VOLT : "rgba(255,255,255,0.85)" }}>{l}</span>
      ))}
    </div>
  );
}

function Command({ text, tags }: { text: string; tags: string[] }) {
  return (
    <div style={{ ...col, gap: 22 }}>
      <div style={{ ...row, alignItems: "center", gap: 16, padding: "22px 30px", borderRadius: 20, border: "1px solid rgba(255,214,10,0.35)", background: "rgba(255,214,10,0.07)" }}>
        <span style={{ fontSize: 28, color: VOLT }}>$</span>
        <span style={{ fontSize: 28 }}>{text}</span>
      </div>
      <Chips items={tags} />
    </div>
  );
}

function Chips({ items }: { items: string[] }) {
  return (
    <div style={{ ...row, flexWrap: "wrap", gap: 12 }}>
      {items.map((t) => (
        <span key={t} style={{ fontSize: 22, padding: "10px 20px", borderRadius: 999, border: "1px solid rgba(255,255,255,0.14)", color: "rgba(255,255,255,0.75)" }}>{t}</span>
      ))}
    </div>
  );
}

function Picture({ v }: { v: Visual }) {
  if (v.kind === "stats") return <Stats items={v.items} />;
  if (v.kind === "bars") return <Bars rows={v.rows} />;
  if (v.kind === "code") return <Code lines={v.lines} />;
  if (v.kind === "command") return <Command text={v.text} tags={v.tags} />;
  return <Chips items={v.items} />;
}

export function OgCard({ card }: { card: Card }) {
  const bare = card.visual.kind === "list" && card.visual.items.length === 0;
  return (
    <div style={{ ...col, width: "100%", height: "100%", padding: "56px 64px", color: "white", background: "radial-gradient(circle at 92% -8%, rgba(255,214,10,0.30), rgba(255,214,10,0) 46%), #07070a" }}>
      <div style={{ ...row, alignItems: "center", justifyContent: "space-between" }}>
        <div style={{ ...row, alignItems: "center", gap: 14 }}>
          <div style={{ width: 20, height: 20, borderRadius: 10, background: VOLT, boxShadow: "0 0 24px rgba(255,214,10,0.8)" }} />
          <span style={{ fontSize: 32, fontWeight: 600, letterSpacing: -0.5 }}>volt.rs</span>
          {card.section && <span style={{ fontSize: 32, color: "rgba(255,255,255,0.35)" }}>/ {card.section}</span>}
        </div>
        <span style={{ fontSize: 22, color: "rgba(255,255,255,0.4)" }}>volt.but.red{card.path === "/" ? "" : card.path.replace(/\/$/, "")}</span>
      </div>
      <div style={{ ...col, marginTop: bare ? 120 : 52, gap: 18 }}>
        <span style={{ fontSize: bare ? 92 : card.title.length > 28 ? 60 : 72, fontWeight: 700, letterSpacing: -2.5, lineHeight: 1.02 }}>{card.title}</span>
        <span style={{ fontSize: 28, lineHeight: 1.4, color: "rgba(255,255,255,0.6)", maxWidth: 1000 }}>{card.lead}</span>
      </div>
      <div style={{ ...col, marginTop: "auto", paddingTop: 28 }}>{!bare && <Picture v={card.visual} />}</div>
      {bare && <div style={{ ...row, height: 6, width: 160, borderRadius: 3, background: VOLT, marginTop: 24 }} />}
    </div>
  );
}
