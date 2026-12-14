import { ImageResponse } from "next/og";

export function GET(request: Request) {
  const title = new URL(request.url).searchParams.get("title") ?? "volt.rs";
  return new ImageResponse(
    (
      <div
        style={{
          display: "flex",
          width: "100%",
          height: "100%",
          alignItems: "center",
          justifyContent: "center",
          background: "linear-gradient(135deg, #0f172a, #1e3a8a)",
          color: "white",
          fontSize: 72,
        }}
      >
        {title}
      </div>
    ),
    { width: 1200, height: 630 },
  );
}
