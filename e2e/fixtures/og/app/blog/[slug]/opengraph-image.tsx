import { ImageResponse } from "next/og";

export const size = { width: 600, height: 315 };

export default async function Image({ params }: { params: Promise<{ slug: string }> }) {
  const { slug } = await params;
  return new ImageResponse(
    <div style={{ display: "flex", width: "100%", height: "100%", background: "#1e3a8a", color: "#fff", fontSize: 48 }}>
      {slug}
    </div>,
    size,
  );
}
