import type { AnchorHTMLAttributes, ForwardRefExoticComponent, RefAttributes } from "react";

export type Href = string | { pathname?: string; query?: Record<string, string>; hash?: string };

export interface LinkProps extends Omit<AnchorHTMLAttributes<HTMLAnchorElement>, "href"> {
  href: Href;
  replace?: boolean;
  scroll?: boolean;
  prefetch?: boolean;
  /** `[i18n]` locale to link to; `false` uses `href` as given. Defaults to the current locale. */
  locale?: string | false;
  /** Called before a client-side navigation; `event.preventDefault()` cancels it. */
  onNavigate?: (event: { preventDefault(): void }) => void;
}

/** `{ pending }` of the nearest `Link`: `true` from its click until the navigation it started completes. */
export function useLinkStatus(): { pending: boolean };

declare const Link: ForwardRefExoticComponent<LinkProps & RefAttributes<HTMLAnchorElement>>;
export default Link;
export { Link };
