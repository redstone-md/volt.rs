interface ShareCardProps {
  eyebrow: string;
  title: string;
  footer: string;
}

/** Layout of the Open Graph cards, drawn by `ImageResponse` (flexbox only, inline styles). */
export function ShareCard({ eyebrow, title, footer }: ShareCardProps) {
  return (
    <div
      style={{
        display: "flex",
        flexDirection: "column",
        justifyContent: "space-between",
        width: "100%",
        height: "100%",
        padding: 72,
        background: "linear-gradient(135deg, #0a0a0a 0%, #1c1917 60%, #422006 100%)",
        color: "#fafafa",
      }}
    >
      <div style={{ display: "flex", fontSize: 28, color: "#facc15", letterSpacing: 2 }}>{eyebrow.toUpperCase()}</div>
      <div style={{ display: "flex", fontSize: 72, fontWeight: 700, lineHeight: 1.1 }}>{title}</div>
      <div style={{ display: "flex", fontSize: 28, color: "#a8a29e" }}>{footer}</div>
    </div>
  );
}
