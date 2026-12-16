import authShot from "@/content/templates/auth.webp";
import blogShot from "@/content/templates/blog-home.webp";
import blogOg from "@/content/templates/blog-og.webp";
import blogPost from "@/content/templates/blog.webp";
import dashShot from "@/content/templates/dashboard.webp";
import dashOrders from "@/content/templates/dashboard-orders.webp";
import defaultShot from "@/content/templates/default.webp";
import fullstackShot from "@/content/templates/fullstack.webp";
import fullstackSettings from "@/content/templates/fullstack-settings.webp";
import fullstackSignIn from "@/content/templates/fullstack-sign-in.webp";
import saasShot from "@/content/templates/saas.webp";
import saasBilling from "@/content/templates/saas-billing.webp";
import saasTeam from "@/content/templates/saas-team.webp";
import storeShot from "@/content/templates/store.webp";
import storeAdmin from "@/content/templates/store-admin.webp";
import storeProduct from "@/content/templates/store-product.webp";
import webShot from "@/content/templates/web.webp";

export type Shot = { src: string; width: number; height: number; alt: string };
export type Template = {
  name: string;
  title: string;
  summary: string;
  shots: Shot[];
  features: string[];
  needs: string;
  extends?: string;
};

const REPO = "https://github.com/redstone-md/volt.rs/tree/main/crates/voltrs-cli/templates";
export const templateSource = (name: string) => `${REPO}/${name}`;
export const createCommand = (name: string) =>
  name === "default" ? "npm create volt-rs@latest my-app" : `npm create volt-rs@latest my-app -- --template ${name}`;

const shot = (img: { src: string; width: number; height: number }, alt: string): Shot => ({ ...img, alt });

/** The templates `npm create volt-rs` and `volt new --template` can scaffold. Keep in sync with docs/getting-started.md. */
export const TEMPLATES: Template[] = [
  {
    name: "default",
    title: "Todo list",
    summary: "The starting point: a Rust loader feeds the page, server actions change it, and the forms keep working with JavaScript off.",
    shots: [shot(defaultShot, "Todo list rendered by the default template")],
    features: ["Rust #[loader] and #[action]", "Forms without JavaScript", "Typed @volt/api client", "Tailwind CSS v4 and shadcn/ui"],
    needs: "Rust 1.88",
  },
  {
    name: "web",
    title: "React only",
    summary: "The same pages without a Rust server, for static sites and route handlers. Add Cargo.toml and server/main.rs when you need Rust.",
    shots: [shot(webShot, "Counter page of the web template")],
    features: ["No Rust toolchain needed", "volt export to static files", "Route handlers in QuickJS", "Tailwind CSS v4 and shadcn/ui"],
    needs: "Node.js only",
  },
  {
    name: "blog",
    title: "Blog",
    summary: "Prerendered posts with share images drawn from JSX, a feed built once at build time, and a like counter served by Rust on a static page.",
    shots: [
      shot(blogShot, "Post list of the blog template"),
      shot(blogPost, "A post with its like button"),
      shot(blogOg, "Open Graph image generated for a post"),
    ],
    features: ["generateStaticParams and generateMetadata", "Open Graph images with ImageResponse", "app/sitemap.ts, app/robots.ts, RSS", "Likes through a Rust action and API route"],
    needs: "Rust 1.91",
    extends: "default",
  },
  {
    name: "auth",
    title: "Accounts",
    summary: "Sign-up and sign-in with field errors, Argon2 password hashing, server-side sessions in a private cookie and pages only admins may open.",
    shots: [shot(authShot, "Sign-in form of the auth template")],
    features: ["useActionState with per-field errors", "Sessions in an encrypted cookie", "signed_in and admin guards", "middleware.ts and 401/403 pages"],
    needs: "Rust 1.88, VOLT_SECRET in production",
    extends: "default",
  },
  {
    name: "dashboard",
    title: "Admin dashboard",
    summary: "A sidebar shell with KPI cards and a revenue chart from a Rust loader, an orders table filtered through the URL, and status changes with revalidation.",
    shots: [shot(dashShot, "Overview page of the dashboard template"), shot(dashOrders, "Orders table with filters")],
    features: ["Filters and pages in the query string", "loading.tsx on navigation", "Rust action with revalidation", "Rust enums as TypeScript unions"],
    needs: "Rust 1.88",
    extends: "default",
  },
  {
    name: "fullstack",
    title: "Full-stack starter",
    summary: "Accounts for a real product: email and OAuth sign-in, email links, sessions per device and an admin area, on SQLite, PostgreSQL, MySQL or MongoDB with optional Redis.",
    shots: [
      shot(fullstackShot, "Landing page of the fullstack template"),
      shot(fullstackSignIn, "Sign-in page with OAuth providers"),
      shot(fullstackSettings, "Account settings with sessions and linked providers"),
    ],
    features: ["GitHub, Google and Discord with PKCE", "Verification and reset emails over SMTP", "--db sqlite|postgres|mysql|mongodb, --cache memory|redis", "React Bits components"],
    needs: "Rust 1.88, VOLT_SECRET in production",
    extends: "default",
  },
  {
    name: "saas",
    title: "SaaS starter",
    summary: "The full-stack starter plus teams with roles and email invitations, plans with seat limits, Stripe Checkout, the customer portal and webhooks, and a landing page with pricing.",
    shots: [
      shot(saasShot, "Landing page of the saas template"),
      shot(saasBilling, "Team billing page with plans and seats"),
      shot(saasTeam, "Team members and invitations"),
    ],
    features: ["Teams, roles and invitations", "Stripe Checkout, portal and signed webhooks", "Seat limits per plan", "React Bits and Magic UI landing"],
    needs: "Rust 1.88, Stripe keys for payments",
    extends: "fullstack",
  },
  {
    name: "store",
    title: "Online store",
    summary: "A full shop on the full-stack starter: catalog with categories and filters, cart, checkout with payments, several warehouses with stock reserved at checkout, an admin panel, and a JSON and 1C exchange for filling the database.",
    shots: [
      shot(storeShot, "Catalog with category tree and filters"),
      shot(storeProduct, "Product page with variants and stock per warehouse"),
      shot(storeAdmin, "Admin order page with the stock split across two warehouses"),
    ],
    features: ["Stripe, YooKassa or cash on delivery", "Stock per warehouse, reserved by priority", "JSON import API and CommerceML for 1C", "--db sqlite|postgres|mysql|mongodb, --cache memory|redis"],
    needs: "Rust 1.88, VOLT_SECRET in production",
    extends: "fullstack",
  },
];
