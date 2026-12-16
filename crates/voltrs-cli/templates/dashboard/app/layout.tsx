import type { LayoutProps, Metadata } from "volt-rs";

import { Sidebar } from "@/components/sidebar";

import "./globals.css";

export const metadata: Metadata = {
  title: { default: "{{name}}", template: "%s · {{name}}" },
  description: "An admin dashboard built with volt.rs, Tailwind CSS and shadcn/ui.",
  icons: "/favicon.svg",
  robots: { index: false },
};

export default function RootLayout({ children }: LayoutProps) {
  return (
    <html lang="en">
      <body className="min-h-screen md:flex">
        <Sidebar />
        <main className="flex-1 px-6 py-8 md:px-10">{children}</main>
      </body>
    </html>
  );
}
