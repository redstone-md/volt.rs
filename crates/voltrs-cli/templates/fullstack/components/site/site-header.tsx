import Link from "volt-rs/link";

import { Brand } from "@/components/site/brand";
import { HeaderExtra } from "@/components/site/header-extra";
import { Button } from "@/components/ui/button";
import { siteLinks } from "@/lib/nav";

/** Header of the public pages. Signed-in visitors who open "Sign in" go straight to the dashboard. */
export function SiteHeader() {
  return (
    <header className="sticky top-0 z-40 border-b border-border/60 bg-background/70 backdrop-blur-xl">
      <nav className="mx-auto flex h-16 max-w-6xl items-center gap-8 px-6 text-sm">
        <Brand />
        <div className="hidden items-center gap-6 md:flex">
          {siteLinks.map((link) => (
            <Link key={link.href} href={link.href} className="text-muted-foreground transition hover:text-foreground">
              {link.label}
            </Link>
          ))}
        </div>
        <div className="ml-auto flex items-center gap-2">
          <HeaderExtra />
          <Button asChild variant="ghost" size="sm">
            <Link href="/sign-in">Sign in</Link>
          </Button>
          <Button asChild size="sm">
            <Link href="/sign-up">Get started</Link>
          </Button>
        </div>
      </nav>
    </header>
  );
}
