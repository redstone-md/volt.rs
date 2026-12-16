import type { LayoutProps, Metadata } from "volt-rs";
import { Geist, Geist_Mono } from "next/font/google";

import "./globals.css";

const sans = Geist({ subsets: ["latin"], weight: ["400", "500", "600", "700"], variable: "--font-geist" });
const mono = Geist_Mono({ subsets: ["latin"], weight: ["400", "500"], variable: "--font-geist-mono" });

export const metadata: Metadata = {
  title: { default: "{{name}}", template: "%s · {{name}}" },
  description: "Accounts, OAuth and any database on a Rust server, with a React front end.",
  icons: "/favicon.svg",
  openGraph: { type: "website", siteName: "{{name}}" },
};

export default function RootLayout({ children }: LayoutProps) {
  return (
    <html lang="en" className={`dark ${sans.variable} ${mono.variable}`}>
      <body className="min-h-screen">{children}</body>
    </html>
  );
}
