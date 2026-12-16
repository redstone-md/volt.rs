#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, readdirSync, readFileSync, renameSync, rmdirSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline/promises";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const version = JSON.parse(readFileSync(join(here, "package.json"), "utf8")).version;
const templates = join(here, "templates");
const color = (code, text) => (process.stdout.isTTY ? `\x1b[${code}m${text}\x1b[0m` : text);

function parseArgs(argv) {
  const options = { template: null, install: true, name: null, choices: {} };
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === "--template" || arg === "-t") options.template = argv[++i];
    else if (arg === "--db" || arg === "--cache") options.choices[arg.slice(2)] = argv[++i];
    else if (arg === "--no-install") options.install = false;
    else if (arg === "--web") options.template = "web";
    else if (arg === "--help" || arg === "-h") options.help = true;
    else if (!arg.startsWith("-")) options.name = arg;
  }
  return options;
}

function packageManager() {
  const agent = process.env.npm_config_user_agent ?? "";
  return ["pnpm", "yarn", "bun"].find((pm) => agent.startsWith(pm)) ?? "npm";
}

function hasCargo() {
  return spawnSync("cargo", ["--version"], { stdio: "ignore" }).status === 0;
}

function render(dir, values) {
  for (const entry of readdirSync(dir)) {
    const path = join(dir, entry);
    if (statSync(path).isDirectory()) {
      render(path, values);
      continue;
    }
    if (/\.(png|jpg|jpeg|gif|webp|ico|woff2?)$/.test(entry)) continue;
    let text = readFileSync(path, "utf8");
    for (const [key, value] of Object.entries(values)) text = text.replaceAll(`{{${key}}}`, value);
    writeFileSync(path, text);
    if (entry.startsWith("_") && !entry.startsWith("__")) renameSync(path, join(dir, `.${entry.slice(1)}`));
  }
}

// A template may hold only its differences from another one, named by `extends` in its template.json.
// It may also declare creation options (`{{key}}` placeholders), npm scripts to run after installing, and
// files of the templates below it to leave out.
function load(template) {
  const result = { layers: [], options: {}, setup: null };
  const excluded = [];
  for (let name = template; name; ) {
    const dir = join(templates, name);
    if (!existsSync(dir) || result.layers.some((layer) => layer.dir === dir)) return null;
    const path = join(dir, "template.json");
    const manifest = existsSync(path) ? JSON.parse(readFileSync(path, "utf8")) : {};
    result.layers.unshift({ dir, skip: [...excluded] });
    excluded.push(...(manifest.exclude ?? []));
    result.options = { ...manifest.options, ...result.options };
    result.setup ??= manifest.setup ?? null;
    name = manifest.extends;
  }
  result.setup ??= [];
  return result;
}

function resolveOptions(template, spec, choices) {
  for (const key of Object.keys(choices)) {
    if (!spec[key]) throw new Error(`the ${template} template has no --${key} option`);
  }
  const values = {};
  for (const [key, option] of Object.entries(spec)) {
    const value = choices[key] ?? option.default;
    if (!option.choices.includes(value)) throw new Error(`--${key} must be one of: ${option.choices.join(", ")}`);
    values[key] = value;
  }
  return values;
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  if (options.help) {
    console.log(
      "Usage: npm create volt-rs@latest [dir] [--template default|web|blog|auth|dashboard|fullstack|saas|store]\n" +
        "         [--db sqlite|postgres|mysql|mongodb] [--cache memory|redis] [--no-install]",
    );
    return;
  }
  console.log(`\n  ${color("1;33", "⚡ volt.rs")} ${version}\n`);
  let name = options.name;
  if (!name) {
    const rl = createInterface({ input: process.stdin, output: process.stdout });
    name = (await rl.question("  Project name: ")).trim() || "volt-app";
    rl.close();
  }
  const target = resolve(name);
  if (existsSync(target) && readdirSync(target).length > 0) {
    console.error(`  ${target} already exists and is not empty`);
    process.exit(1);
  }
  const template = options.template ?? (hasCargo() ? "default" : "web");
  const loaded = load(template);
  if (!loaded) {
    console.error(`  unknown template "${template}" (use default, web, blog, auth, dashboard, fullstack, saas or store)`);
    process.exit(1);
  }
  let choices;
  try {
    choices = resolveOptions(template, loaded.options, options.choices);
  } catch (error) {
    console.error(`  ${error.message}`);
    process.exit(1);
  }
  if (template !== "web" && !hasCargo()) {
    console.log(`  ${color("33", "!")} Rust is not installed; the server needs it. Get it at https://rustup.rs\n`);
  }
  const slug = basename(target).toLowerCase().replace(/[^a-z0-9-]/g, "-");
  for (const { dir, skip } of loaded.layers) {
    const left = new Set(["template.json", ...skip].map((path) => join(dir, path)));
    cpSync(dir, target, { recursive: true, filter: (source) => !left.has(source) });
    // cpSync creates the folder of a left-out file before filtering it; drop the ones left empty.
    for (const path of skip) {
      const folder = dirname(join(target, path));
      if (folder !== target && existsSync(folder) && readdirSync(folder).length === 0) rmdirSync(folder);
    }
  }
  render(target, { name: slug, version, ...choices });
  const summary = Object.entries(choices).map(([key, value]) => `${key}: ${value}`).join(", ");
  console.log(`  ${color("32", "✓")} created ${name} (${template} template${summary ? `, ${summary}` : ""})`);

  const pm = packageManager();
  if (options.install) {
    console.log(`  installing dependencies with ${pm}…\n`);
    const result = spawnSync(pm, ["install"], { cwd: target, stdio: "inherit", shell: process.platform === "win32" });
    if (result.status !== 0) console.log(`\n  ${color("33", "!")} ${pm} install failed; run it manually`);
    for (const script of loaded.setup) {
      const run = spawnSync(pm, ["run", script], { cwd: target, stdio: "inherit", shell: process.platform === "win32" });
      if (run.status !== 0) console.log(`\n  ${color("33", "!")} ${pm} run ${script} failed; run it manually`);
    }
  }
  const later = options.install ? [] : [`${pm} install`, ...loaded.setup.map((script) => `${pm} run ${script}`)];
  const steps = [`cd ${name}`, ...later, `${pm} run dev`].map((step) => `    ${step}`).join("\n");
  console.log(`\n  Next steps:\n\n${steps}\n`);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
