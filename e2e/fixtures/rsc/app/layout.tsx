import Link from "next/link";
import Visits from "./visits";
import "./globals.css";

export const metadata = { title: "RSC fixture" };

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>
        <nav>
          <Link href="/">Home</Link> <Link href="/about">About</Link> <Link href="/missing">Missing</Link> <Link href="/boom">Boom</Link>
        </nav>
        <Visits />
        <main>{children}</main>
      </body>
    </html>
  );
}
