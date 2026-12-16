import type { AppProps } from "next/app";

import { fontClasses } from "@/lib/fonts";
import "../app/globals.css";

export default function App({ Component, pageProps }: AppProps) {
  return (
    <div className={`${fontClasses} min-h-screen bg-ink font-sans text-white`}>
      <Component {...pageProps} />
    </div>
  );
}
