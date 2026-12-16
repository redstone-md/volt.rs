import { ImageResponse } from "volt-rs/og";

export const size = { width: 32, height: 32 };
export const contentType = "image/png";

export default function Icon() {
  return new ImageResponse(
    <div
      style={{
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        width: "100%",
        height: "100%",
        borderRadius: 8,
        background: "#0a0a0a",
        color: "#facc15",
        fontSize: 22,
        fontWeight: 700,
      }}
    >
      V
    </div>,
    size,
  );
}
