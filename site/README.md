# volt.rs site

The landing page and documentation at https://redstone-md.github.io/volt.rs/, built with volt itself and exported as static files.

```bash
cd site
npm install
npm run dev      # http://localhost:3000/volt.rs/
npm run build    # static site in out/
```

- `app/page.tsx` is the landing page (App Router). The benchmark figures and the memory trace live in `lib/data.ts`.
- `pages/docs/` renders the guides from `../docs/*.md` (Pages Router, `getStaticProps`). `scripts/docs.mjs` converts the Markdown to `content/docs.json` before every build; a new file in `docs/` must be added to `SECTIONS` there.
- `components/rb/` and `components/magicui/` are React Bits and Magic UI components copied from their registries.

`.github/workflows/site.yml` deploys the site to GitHub Pages on every push to `main` that touches `site/` or `docs/`, and on every published release. In the repository settings, Pages must use **GitHub Actions** as its source.

On every release, update `lib/data.ts` with the numbers from `docs/benchmarks.md`.
