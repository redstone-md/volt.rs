import { unlinkAccount, type LinkedAccount, type ProviderInfo } from "@volt/api";
import Form from "volt-rs/form";

import { Button } from "@/components/ui/button";

/** Every configured provider, with a link or unlink button. */
export function LinkedAccounts({ providers, linked }: { providers: ProviderInfo[]; linked: LinkedAccount[] }) {
  if (providers.length === 0) {
    return <p className="text-sm text-muted-foreground">No OAuth provider is configured. Set GITHUB_CLIENT_ID and friends in .env.</p>;
  }
  return (
    <ul className="divide-y rounded-md border">
      {providers.map((provider) => {
        const account = linked.find((item) => item.provider === provider.id);
        return (
          <li key={provider.id} className="flex items-center justify-between gap-4 px-4 py-3 text-sm">
            <span>
              {provider.name}
              {account && <span className="ml-2 text-xs text-muted-foreground">linked</span>}
            </span>
            {account ? (
              <Form action={unlinkAccount}>
                <input type="hidden" name="provider" value={provider.id} />
                <Button type="submit" variant="ghost" size="sm">
                  Unlink
                </Button>
              </Form>
            ) : (
              <Button asChild variant="outline" size="sm">
                <a href={`/auth/${provider.id}?link=1`}>Link</a>
              </Button>
            )}
          </li>
        );
      })}
    </ul>
  );
}
