# {{name}}

A [volt.rs](https://github.com/redstone-md/volt.rs) blog: static posts with generated share images, a feed and likes served by Rust.

```bash
npm run dev
```

| Feature | Where |
| --- | --- |
| Posts as typed data, prerendered at build time | `content/posts.ts`, `app/blog/[slug]/page.tsx` (`generateStaticParams`, `dynamicParams = false`) |
| Per-post metadata | `generateMetadata` in `app/blog/[slug]/page.tsx` |
| Open Graph images drawn from JSX | `app/opengraph-image.tsx`, `app/blog/[slug]/opengraph-image.tsx`, `components/share-card.tsx` |
| Generated icon | `app/icon.tsx` |
| Sitemap and robots in code | `app/sitemap.ts`, `app/robots.ts` |
| RSS feed built once at `volt build` | `app/feed.xml/route.ts` (`dynamic = "force-static"`) |
| Likes: Rust action and API route on a static page | `server/main.rs`, `components/like-button.tsx` |

Share images need the `og` feature of `voltrs`, already on in `Cargo.toml`. Open `/opengraph-image` or `/blog/<slug>/opengraph-image` to see them.

```bash
npm run build && npm run start
```
