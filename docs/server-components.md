# React Server Components

Experimental. With `[build] rsc = true`, App Router pages, layouts and the other segment files are React Server Components, as in Next.js: they render on the server only, can be `async` and await data directly, and their code never reaches the browser. Only modules that start with `'use client'`, and what they import, are bundled for the browser and hydrated there. Pages Router pages render as before.

```toml
[build]
rsc = true
```

The Flight renderer must be installed in the version of React the app uses:

```bash
npm install react-server-dom-webpack@$(node -p "require('react/package.json').version")
```

`volt build` stops with this command when the package is missing or its version differs from `react`.

## What works

```tsx
// app/page.tsx: a Server Component
import { headers } from "next/headers";
import { Counter } from "./counter";

export default async function Home() {
  const posts = await fetch("https://api.example.com/posts").then((r) => r.json());
  const agent = (await headers()).get("user-agent");
  return (
    <>
      <h1>{posts.length} posts</h1>
      <Counter start={posts.length} />
    </>
  );
}
```

```tsx
// app/counter.tsx: a Client Component
"use client";
import { useState } from "react";

export function Counter({ start }: { start: number }) {
  const [count, setCount] = useState(start);
  return <button onClick={() => setCount(count + 1)}>{count}</button>;
}
```

- `page`, `layout`, `template`, `loading`, `not-found`, `forbidden`, `unauthorized` and `default` files are Server Components; `error` and `global-error` files must be Client Components (`'use client'`), as in Next.js.
- Server Components may be `async`, call `headers()`, `cookies()`, `connection()`, `notFound()`, `redirect()`, `forbidden()` and `unauthorized()`, and import CSS, CSS modules and `next/font`. Pages still receive `{ data, params, searchParams }`, with `data` from the Rust loader.
- `generateMetadata`, `generateViewport`, `generateStaticParams`, `revalidate`, `dynamic` and the other segment exports work as before. Metadata resolves on the server only.
- Props passed from a Server Component to a Client Component must be serializable by React: plain data, dates, promises, elements and other Client Components, not functions.
- `Link`, `Image`, `Script`, `Form` and the actions hooks are Client Components and can be used from Server Components.
- Client navigations fetch the next page's payload from `/_volt/data` and keep mounted layouts and their client state.
- `'use client'` in installed packages is honored the same way.

## How it works

`volt build` bundles the app three times. The Server Components bundle is built with the `react-server` condition and replaces every `'use client'` module with client references. The server bundle and the browser bundle hold the client modules; in the browser each one is a chunk loaded when a payload references it. On a request, the server renders the page to a Flight payload with the Server Components bundle, turns the payload into HTML in the same QuickJS worker, and inlines the payload in the document for hydration. Layouts and templates receive their `children` as a placeholder that the client tree fills, so the error, access and loading boundaries around each segment keep working.

## Limitations

- Server Actions (`'use server'`) are not supported yet; Rust actions work as before.
- The payload is rendered completely before the HTML streams: `loading.tsx` and Suspense inside Server Components do not stream yet.
- Parallel route slots render their page or `default` without the slot's own layouts and boundaries; intercepting routes are not supported.
- Instant loading states on navigation (`loading.tsx` shown before the payload arrives) are not shown yet.
- `volt export` does not support it yet.
- An error thrown by a Server Component during the server render shows the error page with status 500, as without Server Components; during a client navigation the nearest `error.tsx` catches it.
