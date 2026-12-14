import { ImageResponse } from "next/og";

export const alt = "volt.rs share image";
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default function Image() {
  return new ImageResponse(
    <div style={{ display: "flex", width: "100%", height: "100%", background: "#0f172a", color: "#fff", fontSize: 96 }}>
      volt.rs
    </div>,
    size,
  );
}
