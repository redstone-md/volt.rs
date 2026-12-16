// Builds a fixture app against the local crates and packages, serves it and runs its browser test.
// Usage: node e2e/run.mjs <fixture> [--keep] [--dev]
//        node e2e/run.mjs template:<name> [--keep]   scaffolds `volt new --template <name>`, tested by template-<name>.test.js
// With --dev, or `"e2e": { "dev": true }` in the fixture's package.json, the app runs under `volt dev`
// instead of a production build, and the test may edit the files in APP_DIR.
// Env: VOLT_BIN (default target/debug/volt), PORT (default 3900), E2E_DIR (default /tmp/volt-e2e),
//      E2E_TEMPLATE_DB and E2E_TEMPLATE_CACHE (passed as --db and --cache to templates that take them).
// A template test may have an `<name>.env` file next to it with KEY=value lines for the server.
import { spawn, spawnSync } from "node:child_process";
import { cpSync, existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, "..");
const [fixture, ...flags] = process.argv.slice(2);
if (!fixture) {
  console.error("usage: node e2e/run.mjs <fixture>");
  process.exit(2);
}
const template = fixture.startsWith("template:") ? fixture.slice("template:".length) : null;
const name = template ? `template-${template}` : fixture;
const test = join(here, `${name}.test.js`);
const volt = resolve(process.env.VOLT_BIN ?? join(repo, "target", "debug", "volt"));
const port = process.env.PORT ?? "3900";
const dir = join(process.env.E2E_DIR ?? "/tmp/volt-e2e", `${name}-${port}`);

const run = (command, args, options = {}) => {
  const result = spawnSync(command, args, { stdio: "inherit", cwd: dir, ...options });
  if (result.status !== 0) {
    console.error(`failed: ${command} ${args.join(" ")}`);
    process.exit(1);
  }
};

rmSync(dir, { recursive: true, force: true });
const options = [
  ["--db", process.env.E2E_TEMPLATE_DB],
  ["--cache", process.env.E2E_TEMPLATE_CACHE],
].flatMap(([flag, value]) => (value ? [flag, value] : []));
if (template) run(volt, ["new", dir, "--template", template, "--no-install", ...options], { cwd: repo });
else cpSync(join(here, "fixtures", fixture), dir, { recursive: true });
const pkgPath = join(dir, "package.json");
const pkg = JSON.parse(readFileSync(pkgPath, "utf8"));
pkg.dependencies = { ...pkg.dependencies, "volt-rs": `file:${join(repo, "packages", "volt-rs")}` };
writeFileSync(pkgPath, JSON.stringify(pkg, null, 2));
const cargoPath = join(dir, "Cargo.toml");
if (existsSync(cargoPath)) {
  const path = `path = ${JSON.stringify(join(repo, "crates", "voltrs"))}`;
  // Keeps the features of `voltrs = { version = "...", features = [...] }`.
  const cargo = readFileSync(cargoPath, "utf8")
    .replace(/^voltrs = \{ version = "[^"]*"/m, `voltrs = { ${path}`)
    .replace(/^voltrs = ".*"$/m, `voltrs = { ${path} }`);
  writeFileSync(cargoPath, cargo);
}
run("npm", ["install", "--install-links", "--no-audit", "--no-fund", "--loglevel=error"]);
for (const script of template ? setupScripts(template) : []) run("npm", ["run", script]);
const dev = flags.includes("--dev") || pkg.e2e?.dev === true;
if (!dev) run(volt, ["build"]);

const serverEnv = { VOLT_SECRET: "e2e-only-secret-of-at-least-thirty-two-bytes", ...process.env, ...envFile(), PORT: port };
const server = spawn(volt, [dev ? "dev" : "start"], { cwd: dir, env: serverEnv, stdio: "inherit" });
const base = `http://localhost:${port}`;
let ready = false;
for (let i = 0; i < (dev ? 1200 : 200) && !ready; i++) {
  ready = await fetch(base).then(() => true, () => false);
  if (!ready) await new Promise((r) => setTimeout(r, 100));
}
if (!ready) {
  server.kill();
  console.error("server did not start");
  process.exit(1);
}
const result = spawnSync("node", [test], { stdio: "inherit", env: { ...process.env, BASE_URL: base, APP_DIR: dir } });
server.kill("SIGTERM");
if (!flags.includes("--keep")) rmSync(dir, { recursive: true, force: true });
process.exit(result.status ?? 1);

/** The `setup` scripts of a template, taken from the first template in its `extends` chain that lists them. */
function setupScripts(name) {
  for (let current = name; current; ) {
    const manifest = join(repo, "crates", "voltrs-cli", "templates", current, "template.json");
    if (!existsSync(manifest)) return [];
    const { extends: parent, setup } = JSON.parse(readFileSync(manifest, "utf8"));
    if (setup) return setup;
    current = parent;
  }
  return [];
}

function envFile() {
  const path = join(here, `${name}.env`);
  if (!existsSync(path)) return {};
  const lines = readFileSync(path, "utf8").split("\n").filter((line) => line.includes("=") && !line.startsWith("#"));
  return Object.fromEntries(lines.map((line) => [line.slice(0, line.indexOf("=")).trim(), line.slice(line.indexOf("=") + 1).trim()]));
}
