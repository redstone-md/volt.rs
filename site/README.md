# volt.rs site

The site at https://redstone-md.github.io/volt.rs/, built with volt itself and exported as static files.

```bash
cd site
npm install
npm run dev      # http://localhost:3000/volt.rs/
npm run build    # static site in out/
```

- `app/` holds the App Router pages: the home page, `features/`, `benchmarks/`, `templates/` and `changelog/`.
- `pages/docs/` renders the guides from `../docs/*.md` (Pages Router, `getStaticProps`).
- `scripts/content.mjs` runs before every build and writes `content/*.json`: the docs, the changelog from `../CHANGELOG.md`, the template tables from `../templates/*`, and the Next.js compatibility table from `docs/migrating-from-nextjs.md`. A new file in `docs/` must be added to `SECTIONS` there.
- `components/demos/` are the live template demos on mock data, one per template, built on the browser frame and server log in `components/demo/`. When a template gains a page or an action, update its demo.
- `components/features/` and `components/bench/` are the interactive widgets of the feature and benchmark pages.
- `components/rb/` and `components/magicui/` are React Bits and Magic UI components copied from their registries.

`.github/workflows/site.yml` deploys the site to GitHub Pages on every push to `main` that touches `site/` or `docs/`, and on every published release. In the repository settings, Pages must use **GitHub Actions** as its source.

On every release, update `lib/data.ts` and `lib/bench.ts` with the numbers from `docs/benchmarks.md`.
