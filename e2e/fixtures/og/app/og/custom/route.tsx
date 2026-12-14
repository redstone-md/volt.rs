import { ImageResponse } from "volt-rs/og";

function Badge({ label }: { label: string }) {
  return <span style={{ padding: 8, background: "#facc15", color: "#000" }}>{label}</span>;
}

export function GET() {
  return new ImageResponse(
    (
      <div style={{ display: "flex", width: "100%", height: "100%", background: "#fff" }}>
        <Badge label="icon" />
      </div>
    ),
    { width: 64, height: 64, format: "jpeg", headers: { "cache-control": "public, max-age=60" } },
  );
}
