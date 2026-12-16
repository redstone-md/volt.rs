//! `volt new`: scaffolds a project from the embedded templates.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use include_dir::{Dir, DirEntry, include_dir};
use voltrs::log;

static TEMPLATES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/templates");

pub const TEMPLATE_NAMES: [&str; 8] = ["default", "web", "blog", "auth", "dashboard", "fullstack", "saas", "store"];

/// Describes a template that only holds its differences from another one.
const MANIFEST: &str = "template.json";

/// `template.json`. Catalog fields (`title`, `description`, `tags`) are read by the docs site, not here.
#[derive(serde::Deserialize, Default)]
struct Manifest {
    extends: Option<String>,
    /// Choices made at creation, such as the database: `{{key}}` in the files becomes the chosen value.
    #[serde(default)]
    options: BTreeMap<String, TemplateOption>,
    /// npm scripts to run after installing dependencies, such as one that adds registry components.
    #[serde(default)]
    setup: Vec<String>,
    /// Files of the extended templates this one leaves out, such as a page it moves into a route group.
    #[serde(default)]
    exclude: Vec<String>,
}

#[derive(serde::Deserialize)]
struct TemplateOption {
    choices: Vec<String>,
    default: String,
}

/// One template directory and the files of it that templates above leave out.
struct Layer {
    dir: &'static Dir<'static>,
    skip: Vec<PathBuf>,
}

/// A template with the templates it extends, base first, so later layers overwrite earlier files.
struct Template {
    layers: Vec<Layer>,
    options: BTreeMap<String, TemplateOption>,
    setup: Vec<String>,
}

impl Template {
    fn load(name: &str) -> Result<Self> {
        let mut template = Self { layers: Vec::new(), options: BTreeMap::new(), setup: Vec::new() };
        let mut excluded: Vec<PathBuf> = Vec::new();
        let mut next = Some(name.to_owned());
        while let Some(current) = next {
            if template.layers.len() > TEMPLATE_NAMES.len() {
                bail!("template `{name}` extends itself");
            }
            let dir = TEMPLATES.get_dir(&current).with_context(|| format!("unknown template `{current}`"))?;
            let manifest = match dir.get_file(dir.path().join(MANIFEST)) {
                Some(file) => serde_json::from_slice::<Manifest>(file.contents())?,
                None => Manifest::default(),
            };
            // The template being created wins over the ones it extends.
            for (key, option) in manifest.options {
                template.options.entry(key).or_insert(option);
            }
            if template.setup.is_empty() {
                template.setup = manifest.setup;
            }
            next = manifest.extends;
            // An exclusion applies to the layers below the template that declares it, never to its own files.
            template.layers.insert(0, Layer { dir, skip: excluded.clone() });
            excluded.extend(manifest.exclude.into_iter().map(PathBuf::from));
        }
        Ok(template)
    }

    /// The value of every option: the one asked for, or the default.
    fn resolve(&self, template: &str, chosen: &[(&str, Option<String>)]) -> Result<BTreeMap<String, String>> {
        for (key, value) in chosen {
            if value.is_some() && !self.options.contains_key(*key) {
                bail!("the `{template}` template has no --{key} option");
            }
        }
        let mut values = BTreeMap::new();
        for (key, option) in &self.options {
            let value = chosen.iter().find(|(k, _)| k == key).and_then(|(_, v)| v.clone());
            let value = value.unwrap_or_else(|| option.default.clone());
            if !option.choices.contains(&value) {
                bail!("--{key} must be one of: {}", option.choices.join(", "));
            }
            values.insert(key.clone(), value);
        }
        Ok(values)
    }
}

/// Placeholder values for one project.
struct Values {
    name: String,
    options: BTreeMap<String, String>,
}

impl Values {
    fn render(&self, text: &str) -> String {
        let mut text = text.replace("{{name}}", &self.name).replace("{{version}}", env!("CARGO_PKG_VERSION"));
        for (key, value) in &self.options {
            text = text.replace(&format!("{{{{{key}}}}}"), value);
        }
        text
    }
}

fn target_name(path: &Path) -> PathBuf {
    match path.file_name().and_then(|n| n.to_str()) {
        Some(name) if name.starts_with('_') && !name.starts_with("__") => {
            path.with_file_name(format!(".{}", &name[1..]))
        }
        _ => path.to_path_buf(),
    }
}

fn copy(dir: &Dir<'_>, base: &Path, skip: &[PathBuf], target: &Path, values: &Values) -> Result<()> {
    for entry in dir.entries() {
        match entry {
            DirEntry::Dir(child) => copy(child, base, skip, target, values)?,
            DirEntry::File(file) => {
                let relative = file.path().strip_prefix(base).unwrap_or(file.path());
                if relative == Path::new(MANIFEST) || skip.iter().any(|path| path == relative) {
                    continue;
                }
                let destination = target.join(target_name(relative));
                if let Some(parent) = destination.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                match file.contents_utf8() {
                    Some(text) => std::fs::write(&destination, values.render(text))?,
                    None => std::fs::write(&destination, file.contents())?,
                }
            }
        }
    }
    Ok(())
}

fn package_manager() -> &'static str {
    let agent = std::env::var("npm_config_user_agent").unwrap_or_default();
    ["pnpm", "yarn", "bun"].into_iter().find(|pm| agent.starts_with(pm)).unwrap_or("npm")
}

/// What `volt new` was asked for.
pub struct NewOptions<'a> {
    pub template: &'a str,
    pub install: bool,
    pub db: Option<String>,
    pub cache: Option<String>,
}

pub fn run(path: &Path, options: NewOptions<'_>) -> Result<()> {
    let template = Template::load(options.template)?;
    let chosen = template.resolve(options.template, &[("db", options.db), ("cache", options.cache)])?;
    if path.exists() && path.read_dir().map(|mut d| d.next().is_some()).unwrap_or(true) {
        bail!("{} already exists and is not empty", path.display());
    }
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "volt-app".into());
    let name: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c.to_ascii_lowercase() } else { '-' })
        .collect();
    std::fs::create_dir_all(path)?;
    let values = Values { name, options: chosen };
    for layer in &template.layers {
        copy(layer.dir, layer.dir.path(), &layer.skip, path, &values)?;
    }
    let summary: Vec<String> = values.options.iter().map(|(k, v)| format!("{k}: {v}")).collect();
    let summary = if summary.is_empty() { String::new() } else { format!(" ({})", summary.join(", ")) };
    log::ready(&format!("created {} from the `{}` template{summary}", path.display(), options.template));

    let pm = package_manager();
    if options.install {
        log::info(&format!("installing dependencies with {pm}…"));
        let status = Command::new(pm).arg("install").current_dir(path).status();
        if !status.is_ok_and(|s| s.success()) {
            log::warn(&format!("`{pm} install` failed; run it manually"));
        }
        for script in &template.setup {
            let status = Command::new(pm).args(["run", script]).current_dir(path).status();
            if !status.is_ok_and(|s| s.success()) {
                log::warn(&format!("`{pm} run {script}` failed; run it manually"));
            }
        }
    }
    println!("\n  cd {}", path.display());
    if !options.install {
        println!("  {pm} install");
        for script in &template.setup {
            println!("  {pm} run {script}");
        }
    }
    println!("  {pm} run dev\n");
    Ok(())
}
