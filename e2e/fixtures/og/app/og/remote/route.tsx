import { ImageResponse } from "next/og";

// The host is refused by the default fetch allowlist, so the image is drawn as nothing.
export function GET() {
  return new ImageResponse(
    (
      <div style={{ display: "flex", width: "100%", height: "100%", background: "#222" }}>
        <img src="https://example.invalid/logo.png" width={40} height={40} />
      </div>
    ),
    { width: 200, height: 100 },
  );
}
