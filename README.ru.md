<p align="center">
  <img src="https://raw.githubusercontent.com/redstone-md/volt.rs/main/assets/banner.jpg" alt="volt.rs: React на Rust-сервере" width="100%">
</p>

<p align="center">
  <a href="https://github.com/redstone-md/volt.rs/actions/workflows/ci.yml"><img src="https://github.com/redstone-md/volt.rs/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/voltrs"><img src="https://img.shields.io/crates/v/voltrs.svg" alt="crates.io"></a>
  <a href="https://www.npmjs.com/package/volt-rs"><img src="https://img.shields.io/npm/v/volt-rs.svg" alt="npm"></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT"></a>
</p>

<p align="center"><a href="README.md">English</a> · <b>Русский</b></p>

**volt.rs** — React-фреймворк с сервером на Rust. Страницы пишутся так же, как в App Router Next.js: каталог `app/`, layout-ы, `Link`, `useRouter`, Metadata API, Tailwind CSS и shadcn/ui, либо в стиле Pages Router (`pages/`, `getServerSideProps`, `next/router`). Сервер, загрузчики данных и server actions написаны на Rust. React рендерится на сервере во встроенном JavaScript-движке, поэтому в продакшене нужен один нативный бинарник и не нужен Node.js.

```bash
npm create volt-rs@latest my-app
cd my-app && npm run dev
```

Шаблоны: `default` (задачи с действиями на Rust), `web` (без Rust), `blog` (статические посты, Open Graph-картинки, RSS), `auth` (вход, сессии, guards, middleware), `dashboard` (админка с графиком и таблицами с фильтрами), `fullstack` (аккаунты с почтой и OAuth, админка, на SQLite, PostgreSQL, MySQL или MongoDB с Redis по желанию) и `saas` (команды, приглашения, оплата через Stripe, лендинг с тарифами), все на Tailwind CSS и shadcn/ui; последние два используют компоненты React Bits. Выбор: `npm create volt-rs@latest my-app -- --template auth`; подробнее в [Getting started](https://github.com/redstone-md/volt.rs/blob/main/docs/getting-started.md#create-an-app).

Шаблон `store` — полноценный интернет-магазин поверх `fullstack`: каталог, корзина, оформление заказа с оплатой через Stripe, ЮKassa или наличными при получении, несколько складов, админка и обмен данными через JSON API и 1С (CommerceML); подробнее в [описании шаблона](https://github.com/redstone-md/volt.rs/blob/main/docs/store.md).

## Оглавление

- [Зачем](#зачем)
- [Как это выглядит](#как-это-выглядит)
- [Возможности](#возможности)
- [Как это работает](#как-это-работает)
- [Документация](#документация)
- [Статус](#статус)
- [Как внести вклад](#как-внести-вклад)
- [Лицензия](#лицензия)

## Зачем

То же приложение (список задач на shadcn/ui и Tailwind с server actions), та же машина (4 vCPU), `oha -c 64 -z 10s`:

| | **volt.rs 0.0.7** | Next.js 16.5 |
| --- | ---: | ---: |
| Динамическая SSR-страница | **1 304 req/s** · p50 49 мс | 328 req/s · p50 196 мс |
| Статическая страница | **38 275 req/s** · p50 1,6 мс | 1 962 req/s · p50 31 мс |
| Память в простое | **20 МБ** | 95 МБ |
| Память под нагрузкой | **47 МБ** | 276 МБ |
| Пик памяти при 256 соединениях | **56 МБ** | 367 МБ |
| Холодный старт до первого ответа | **51 мс** | 494 мс |
| Продакшен-сборка | **1,2 с** | 5,7 с |
| Что нужно для деплоя | один бинарник 12 МБ и ассеты | Node.js и `node_modules` |

`next start` работает одним процессом Node.js с настройками по умолчанию; volt рендерит в эластичном пуле воркеров QuickJS: в простое один, под нагрузкой до одного на ядро (по умолчанию не больше 4). Методика и команды для повторения — в [`docs/benchmarks.md`](https://github.com/redstone-md/volt.rs/blob/main/docs/benchmarks.md), там же замеры в жёстких лимитах памяти и CPU.

## Как это выглядит

```rust
// server/main.rs
use voltrs::prelude::*;

#[model]
struct Todo { id: u32, title: String, done: bool }

#[model]
struct NewTodo { title: String }

#[loader("/")]
async fn home(ctx: Ctx) -> Result<Vec<Todo>> {
    ctx.state::<Db>().todos().await
}

#[action]
async fn add_todo(ctx: Ctx, input: NewTodo) -> Result<Todo> {
    if input.title.trim().is_empty() {
        return Err(Error::bad_request("title is required"));
    }
    ctx.state::<Db>().insert(input.title).await
}

fn main() {
    App::new().state(Db::open()).run();
}
```

```tsx
// app/page.tsx
import { addTodo, type PageProps } from "@volt/api";
import Form from "volt-rs/form";

export const metadata = { title: "Todos" };

export default function Home({ data }: PageProps<"/">) {
  return (
    <main>
      <Form action={addTodo}>
        <input name="title" required />
        <button>Add</button>
      </Form>
      <ul>{data.map((todo) => <li key={todo.id}>{todo.title}</li>)}</ul>
    </main>
  );
}
```

`@volt/api` генерируется из Rust-кода: `Todo` и `NewTodo` становятся интерфейсами TypeScript, `add_todo` — типизированной функцией `addTodo`, а `PageProps<"/">` знает, что загрузчик возвращает `Todo[]`. Поменяйте Rust-структуру, и TypeScript покажет, что сломалось.

## Возможности

- **Соглашения App Router**: `page`, `layout`, `loading`, `error`, `global-error`, `not-found` (в том числе вложенные), `forbidden` и `unauthorized` (`forbidden()`, `unauthorized()`), `template`; папки `[slug]`, `[...slug]`, `[[...slug]]`, `(groups)`, `_private`; параллельные маршруты (`@slot`, `default`) и перехватывающие маршруты (`(.)`, `(..)`, `(...)`) для модальных окон; `export const dynamic` (`force-static`, `force-dynamic`, `error`); `useSelectedLayoutSegment(s)` и `useServerInsertedHTML`.
- **Pages Router** рядом: `pages/`, `_app`, `_document`, `404`, `getServerSideProps`, `getStaticProps`, `getStaticPaths` и `next/router` с событиями роутера.
- **Серверный рендеринг** React 19 с гидрацией, дальше клиентская навигация с предзагрузкой, восстановлением скролла и разбиением кода по маршрутам.
- **Потоковый SSR**: сначала уходит оболочка страницы, затем каждая граница `<Suspense>` (`use(promise)`, `lazy`, `next/dynamic`) по мере готовности; поисковые роботы получают страницу целиком. `loading.tsx` появляется сразу при клиентской навигации.
- **Загрузчики, server actions и API-маршруты на Rust** со сгенерированным, полностью типизированным клиентом на TypeScript.
- **Route handlers и middleware из Next.js**: `app/**/route.ts` (`GET`, `POST`, ... с `NextRequest` / `NextResponse`, JSON, бинарные и потоковые ответы вроде server-sent events, пререндер `force-static`) и `middleware.ts` с `next()`, `redirect()`, `rewrite()` и `config.matcher` (включая `has` / `missing`) выполняются в QuickJS; серверный `fetch` ограничен `[server] fetch_allow`.
- **Формы без JavaScript**: `<Form action={...}>` отправляется обычным POST (multipart, так что и с файлами) и с JavaScript превращается в отправку на месте с состоянием ожидания, `useFormStatus` и `useActionState`.
- **Загрузка файлов и валидация**: поля `File` во входных `#[model]`, `ctx.multipart()` в API-маршрутах, ошибки полей через `Error::validation` и `ctx.revalidate_path` для обновления закэшированных страниц и клиентских данных после изменения.
- **Metadata API** (`metadata`, `generateMetadata`, `viewport`, Open Graph, Twitter, robots, alternates, verification), JSON-LD, автоматические `sitemap.xml`, `robots.txt` и `llms.txt`.
- **Файлы метаданных**: `favicon.ico`, `icon.*`, `apple-icon.*`, `opengraph-image.*` (с `.alt.txt`), `twitter-image.*`, `manifest.json`, `robots.txt` и `sitemap.xml` в любом сегменте отдаются и подключаются в head с размерами; `app/sitemap.ts`, `app/robots.ts` и `app/manifest.ts` генерируют их кодом с кэшированием через `revalidate`.
- **Импорты Next.js работают**: `next/link`, `next/navigation`, `next/router`, `next/document`, `next/app`, `next/image`, `next/script`, `next/head`, `next/form`, `next/dynamic`, `next/cache`, `next/server` (`NextRequest`, `NextResponse`, `connection`, `after`), `next/headers` (`headers()`, `cookies()`), `next/og` (`ImageResponse`), `node:async_hooks` (`AsyncLocalStorage`), `next/web-vitals` (`useReportWebVitals`), `next/font/google`, `next/font/local`.
- **Tailwind CSS v4 и shadcn/ui** из коробки; `npx shadcn add` работает.
- **CSS Modules, Sass/SCSS и PostCSS**: `*.module.css` / `*.module.scss` с изолированными именами классов, Sass компилируется на Rust, Lightning CSS встраивает `@import`, переносит ассеты из `url()`, добавляет вендорные префиксы и минифицирует.
- **Шрифты**: совместимые загрузчики `next/font/google` и `next/font/local`; Google Fonts скачиваются при сборке и раздаются с вашего сервера, с предзагрузкой.
- **Изображения**: `<Image>` с пропсами `next/image` (`fill`, `sizes`, `quality`, `priority`, `placeholder="blur"`, `loader`, `overrideSrc`, ...), ресайз по запросу в AVIF или WebP по заголовку `Accept`, удалённые изображения по allow-листу, blur-заглушки статических импортов при сборке и защита от скриптов в SVG и decompression bomb.
- **Статический пререндер** с `generateStaticParams`, `dynamicParams` и `getStaticPaths`, инкрементальная регенерация (stale-while-revalidate), `revalidate_path` по запросу и **статический экспорт** (`volt export`) для любого статического хостинга.
- **Интернационализированная маршрутизация**: `[i18n] locales` с локалью по умолчанию без префикса, префиксы `/de/...`, определение по `Accept-Language` и cookie, `useLocale()`, `<Link locale>`, `ctx.locale()` в Rust, автоматические теги `hreflang` и локализованные карты сайта.
- `base_path` и `trailing_slash`, предварительное сжатие Brotli и gzip, неизменяемое кэширование ассетов, заголовки безопасности, редиректы и rewrites.
- **Dev-сервер** с React Fast Refresh (обновление компонентов с сохранением состояния), горячей заменой CSS, пересборкой Rust и оверлеем ошибок в браузере, при котором страница продолжает работать.
- **Инструкции для ИИ-агентов** в каждом созданном проекте (`AGENTS.md`) и [`llms.txt`](https://github.com/redstone-md/volt.rs/blob/main/llms.txt) для самого фреймворка.

## Как это работает

`volt build` собирает приложение дважды через [rolldown](https://rolldown.rs): ESM-сборку для браузеров с разбиением по маршрутам и однофайловую сборку, которую Rust-сервер выполняет в воркерах [QuickJS](https://github.com/quickjs-ng/quickjs). Запрос маршрутизирует [hyper](https://hyper.rs), выполняется Rust-загрузчик, React рендерит страницу в HTML в воркере, а браузер гидрирует то же дерево. При навигации загружаются только JSON загрузчика и чанк маршрута. Подробности — в [docs/architecture.md](https://github.com/redstone-md/volt.rs/blob/main/docs/architecture.md).

## Документация

Документация пока на английском.

- [Начало работы](https://github.com/redstone-md/volt.rs/blob/main/docs/getting-started.md)
- [Маршрутизация](https://github.com/redstone-md/volt.rs/blob/main/docs/routing.md)
- [Pages Router](https://github.com/redstone-md/volt.rs/blob/main/docs/pages-router.md)
- [Данные: загрузчики, actions, API-маршруты, route handlers](https://github.com/redstone-md/volt.rs/blob/main/docs/data.md)
- [Метаданные и SEO](https://github.com/redstone-md/volt.rs/blob/main/docs/metadata-seo.md)
- [Стили и ассеты](https://github.com/redstone-md/volt.rs/blob/main/docs/styling.md)
- [React Server Components (экспериментально)](https://github.com/redstone-md/volt.rs/blob/main/docs/server-components.md)
- [Статическая генерация, ISR и экспорт](https://github.com/redstone-md/volt.rs/blob/main/docs/static-generation.md)
- [Интернационализированная маршрутизация](https://github.com/redstone-md/volt.rs/blob/main/docs/i18n.md)
- [Конфигурация](https://github.com/redstone-md/volt.rs/blob/main/docs/configuration.md)
- [Деплой](https://github.com/redstone-md/volt.rs/blob/main/docs/deployment.md)
- [Переход с Next.js](https://github.com/redstone-md/volt.rs/blob/main/docs/migrating-from-nextjs.md)
- [CLI](https://github.com/redstone-md/volt.rs/blob/main/docs/cli.md)
- [Архитектура](https://github.com/redstone-md/volt.rs/blob/main/docs/architecture.md)
- [Бенчмарки](https://github.com/redstone-md/volt.rs/blob/main/docs/benchmarks.md)

## Статус

volt.rs на версии 0.0.7. Ядро готово к использованию: маршрутизация (App Router и Pages Router), SSR с потоковой отдачей, гидрация, навигация, actions, метаданные, стили, статическая генерация и сборка покрыты end-to-end-тестами. React Server Components доступны экспериментально через `[build] rsc = true`, пока без Server Actions. См. [CHANGELOG.md](https://github.com/redstone-md/volt.rs/blob/main/CHANGELOG.md).

## Как внести вклад

Issues и pull request-ы приветствуются. Начните с [CONTRIBUTING.md](https://github.com/redstone-md/volt.rs/blob/main/CONTRIBUTING.md) и [AGENTS.md](https://github.com/redstone-md/volt.rs/blob/main/AGENTS.md).

## Лицензия

[MIT](https://github.com/redstone-md/volt.rs/blob/main/LICENSE)
