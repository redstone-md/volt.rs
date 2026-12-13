import type { LayoutProps } from "volt-rs";
import Link, { useLinkStatus } from "volt-rs/link";
import { useReportWebVitals } from "next/web-vitals";

function Vitals() {
  useReportWebVitals((metric) => {
    const w = window as unknown as { vitals?: string[] };
    (w.vitals ??= []).push(metric.name);
  });
  return null;
}

function Pending() {
  const { pending } = useLinkStatus();
  return pending ? <i id="slow-pending">…</i> : null;
}

export const metadata = { title: { default: "streaming", template: "%s · streaming" } };

export default function Root({ children }: LayoutProps) {
  return (
    <html lang="en">
      <body>
        <nav>
          <Link href="/">Home</Link> <Link href="/stream">Stream</Link> <Link href="/slow" prefetch={false}>
            Slow
            <Pending />
          </Link>{" "}
          <Link href="/quick">Quick</Link>
        </nav>
        <main>{children}</main>
        <Vitals />
      </body>
    </html>
  );
}
