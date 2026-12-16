import type { LayoutProps, Metadata } from "volt-rs";

import { fontClasses } from "@/lib/fonts";
import "./globals.css";

export const metadata: Metadata = {
  title: { default: "volt.rs: React on a Rust server", template: "%s · volt.rs" },
  description:
    "Next.js App Router pages and next/* imports served by one native Rust binary. Rust loaders and actions, React rendered on embedded QuickJS, no Node.js in production.",
  icons: "/favicon.svg",
  openGraph: { type: "website", siteName: "volt.rs" },
};

export const viewport = { themeColor: "#07070a", colorScheme: "dark" };

export default function RootLayout({ children }: LayoutProps) {
  return (
    <html lang="en" className={fontClasses}>
      <body className="min-h-screen bg-ink font-sans text-white">{children}</body>
    </html>
  );
}
