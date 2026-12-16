import { ImageResponse } from "volt-rs/og";

import { ShareCard } from "@/components/share-card";

export const alt = "{{name}}";
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default function Image() {
  return new ImageResponse(<ShareCard eyebrow="Blog" title="{{name}}" footer="Built with volt.rs" />, size);
}
