# {{name}}

An admin dashboard on [volt.rs](https://github.com/redstone-md/volt.rs): Tailwind CSS v4 and shadcn/ui on the front, Rust loaders and actions behind it.

```bash
npm run dev
```

| Feature | Where |
| --- | --- |
| App shell with a sidebar that marks the current page | `app/layout.tsx`, `components/sidebar.tsx` (`usePathname`) |
| KPI cards and a revenue chart computed by a Rust loader | `app/page.tsx`, `server/orders/mod.rs`, `components/revenue-chart.tsx` (plain SVG) |
| Filters, search and pagination in the URL, read by the loader | `app/orders/page.tsx` (`ctx.query()`), GET `<Form action="/orders">` |
| Instant loading state on navigation | `app/orders/loading.tsx` |
| Status changes through a Rust action, with revalidation | `app/orders/[id]/page.tsx`, `change_status` in `server/orders/mod.rs` |
| Rust enums shared with TypeScript | `Status` in `server/orders/store.rs` becomes `"pending" \| "paid" \| ...` in `@volt/api` |

Orders are sample data kept in memory (`OrderStore`); replace it with a database. Add more shadcn/ui components with `npx shadcn@latest add <name>`.

```bash
npm run build && npm run start
```
