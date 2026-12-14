import type { ReactNode } from "react";

/** A font for `ImageResponse`: its bytes and the family, weight and style it is registered under. */
export interface ImageResponseFont {
  name: string;
  data: ArrayBuffer | ArrayBufferView;
  weight?: 100 | 200 | 300 | 400 | 500 | 600 | 700 | 800 | 900;
  style?: "normal" | "italic";
}

export interface ImageResponseOptions {
  /** Width in pixels. Defaults to 1200. */
  width?: number;
  /** Height in pixels. Defaults to 630. */
  height?: number;
  /** Fonts the image may use; text falls back to Geist. */
  fonts?: ImageResponseFont[];
  /** Image format. Defaults to `"png"`. */
  format?: "png" | "jpeg" | "webp";
  status?: number;
  statusText?: string;
  headers?: HeadersInit;
}

/** A `Response` whose body is `element` drawn as an image on the server, as `ImageResponse` from `next/og`. */
export declare class ImageResponse extends Response {
  constructor(element: ReactNode, options?: ImageResponseOptions);
}
