import type { ProviderInfo } from "@volt/api";

import { Button } from "@/components/ui/button";

/** One button per configured provider; plain links, since the Rust route redirects to the provider. */
export function OAuthButtons({ providers, next }: { providers: ProviderInfo[]; next?: string }) {
  if (providers.length === 0) return null;
  const query = next ? `?next=${encodeURIComponent(next)}` : "";
  return (
    <div className="space-y-4">
      <div className="grid gap-2">
        {providers.map((provider) => (
          <Button key={provider.id} asChild variant="outline" className="w-full">
            <a href={`/auth/${provider.id}${query}`}>Continue with {provider.name}</a>
          </Button>
        ))}
      </div>
      <div className="flex items-center gap-3 text-xs text-muted-foreground">
        <span className="h-px flex-1 bg-border" />
        or with email
        <span className="h-px flex-1 bg-border" />
      </div>
    </div>
  );
}
