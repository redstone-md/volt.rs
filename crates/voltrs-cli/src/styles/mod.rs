//! Per-stylesheet processing with Lightning CSS: Sass, CSS Modules, `@import` inlining, `url()` assets,
//! vendor prefixes and minification.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::{Context, Result, anyhow};
use lightningcss::bundler::{Bundler, FileProvider, ResolveResult};
use lightningcss::css_modules::{Config as ModulesConfig, CssModuleReference, Pattern};
use lightningcss::dependencies::{Dependency, DependencyOptions};
use lightningcss::printer::PrinterOptions;
use lightningcss::rules::CssRule;
use lightningcss::stylesheet::{MinifyOptions, ParserOptions, StyleSheet};
use lightningcss::targets::{Browsers, Targets};

use crate::csstext::{hoist_imports, is_local};
use crate::media::Media;
use crate::project::Project;

mod sources;

use sources::*;

/// Next.js' default browserslist, used when `package.json` has none.
const DEFAULT_BROWSERS: [&str; 5] = ["chrome 64", "edge 79", "firefox 67", "opera 51", "safari 12"];
const MODULE_PATTERN: &str = "[name]__[local]__[hash]";

pub fn is_stylesheet(ext: &str) -> bool {
    matches!(ext, "css" | "scss" | "sass")
}

pub fn is_module(path: &Path) -> bool {
    path.file_name().is_some_and(|name| {
        let name = name.to_string_lossy();
        [".module.css", ".module.scss", ".module.sass"].iter().any(|suffix| name.ends_with(suffix))
    })
}

fn is_sass(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "scss" || e == "sass")
}

/// One part of a CSS module export: a class of this file or an export of another module.
#[derive(Debug, Clone, PartialEq)]
pub enum ClassPart {
    Name(String),
    Import { specifier: String, name: String },
}

/// A compiled CSS module: its scoped CSS and the classes exported to JavaScript.
#[derive(Debug, Clone)]
pub struct CssModule {
    pub css: String,
    pub exports: BTreeMap<String, Vec<ClassPart>>,
}

#[derive(Debug)]
pub struct Styles {
    root: PathBuf,
    node_modules: PathBuf,
    media: Media,
    browsers: Option<Browsers>,
    /// Compiled CSS modules, shared by the client and server bundles of one build.
    modules: Mutex<HashMap<PathBuf, CssModule>>,
}

impl Styles {
    pub fn new(project: &Project, media: Media) -> Result<Self> {
        let queries = browserslist(&project.root);
        let browsers = Browsers::from_browserslist(&queries).map_err(|e| anyhow!("invalid browserslist: {e}"))?;
        Ok(Self {
            root: project.root.clone(),
            node_modules: project.node_modules(),
            media,
            browsers,
            modules: Mutex::default(),
        })
    }

    fn targets(&self) -> Targets {
        Targets { browsers: self.browsers, ..Targets::default() }
    }

    /// Reads a stylesheet, compiling Sass. `@use` and `@import` resolve relative to the file, then `node_modules`.
    pub fn source(&self, path: &Path) -> Result<String> {
        if !is_sass(path) {
            return std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()));
        }
        let dir = path.parent().unwrap_or(Path::new("."));
        let files = SassFiles { entry_dir: dir.to_path_buf() };
        let options = grass::Options::default().fs(&files).load_path(&self.node_modules).load_path(dir).quiet(true);
        grass::from_path(path, &options).map_err(|e| anyhow!("{}: {e}", path.display()))
    }

    fn relative(&self, path: &Path) -> String {
        crate::util::to_slash(path.strip_prefix(&self.root).unwrap_or(path))
    }

    /// Compiles a CSS module. Class names are derived from the file path, so they stay stable across edits.
    pub fn module(&self, path: &Path) -> Result<CssModule> {
        if let Some(module) = self.modules.lock().ok().and_then(|m| m.get(path).cloned()) {
            return Ok(module);
        }
        let module = self.compile_module(path)?;
        if let Ok(mut modules) = self.modules.lock() {
            modules.insert(path.to_path_buf(), module.clone());
        }
        Ok(module)
    }

    fn compile_module(&self, path: &Path) -> Result<CssModule> {
        let source = self.source(path)?;
        let filename = self.relative(path);
        let pattern = Pattern::parse(MODULE_PATTERN).map_err(|e| anyhow!("{e}"))?;
        let options = ParserOptions {
            filename: filename.clone(),
            css_modules: Some(ModulesConfig { pattern, ..ModulesConfig::default() }),
            ..ParserOptions::default()
        };
        let mut sheet = StyleSheet::parse(&source, options).map_err(|e| anyhow!("{}: {e}", path.display()))?;
        let imported = self.inline_imports(&mut sheet, path)?;
        let (css, exports) = self.print(sheet, false, None)?;
        let css = imported + &css;
        let exports = exports
            .into_iter()
            .map(|(local, export)| {
                let mut parts = vec![ClassPart::Name(export.name)];
                parts.extend(export.composes.into_iter().map(|reference| match reference {
                    CssModuleReference::Local { name } | CssModuleReference::Global { name } => ClassPart::Name(name),
                    CssModuleReference::Dependency { name, specifier } => ClassPart::Import { specifier, name },
                }));
                (local, parts)
            })
            .collect();
        Ok(CssModule { css, exports })
    }

    /// Compiles a global stylesheet with its `@import`s inlined and `url()` assets copied.
    pub fn global(&self, path: &Path) -> Result<String> {
        if is_sass(path) {
            let source = self.source(path)?;
            let options = ParserOptions { filename: self.relative(path), ..ParserOptions::default() };
            let mut sheet = StyleSheet::parse(&source, options).map_err(|e| anyhow!("{}: {e}", path.display()))?;
            let imported = self.inline_imports(&mut sheet, path)?;
            return Ok(imported + &self.print(sheet, false, None)?.0);
        }
        let imports = Imports { files: FileProvider::new(), node_modules: self.node_modules.clone() };
        let mut bundler = Bundler::new(&imports, None, ParserOptions::default());
        let sheet = bundler.bundle(path).map_err(|e| anyhow!("{}: {e}", path.display()))?;
        Ok(self.print(sheet, false, None)?.0)
    }

    /// Takes the local `@import`s out of a sheet parsed without the bundler (Sass output, CSS modules) and
    /// returns their compiled CSS. Remote imports stay; the final pass moves them to the top.
    fn inline_imports(&self, sheet: &mut StyleSheet, origin: &Path) -> Result<String> {
        let mut inlined = String::new();
        let mut kept = Vec::new();
        for rule in std::mem::take(&mut sheet.rules.0) {
            let CssRule::Import(import) = rule else {
                kept.push(rule);
                continue;
            };
            let ResolveResult::File(file) = resolve(&import.url, origin, &self.node_modules) else {
                kept.push(CssRule::Import(import));
                continue;
            };
            let css = if is_module(&file) { self.module(&file)?.css } else { self.global(&file)? };
            inlined.push_str(&conditioned(&import, css)?);
            inlined.push('\n');
        }
        sheet.rules.0 = kept;
        Ok(inlined)
    }

    /// Copies files referenced by relative `url()`s in CSS whose origin is lost, such as Tailwind's output
    /// (it inlines imports without rebasing). Each URL resolves against the first of `dirs` that has the file.
    pub fn rebase(&self, css: &str, dirs: &[PathBuf], minify: bool) -> Result<String> {
        let css = hoist_imports(css);
        let sheet = parse_combined(&css)?;
        Ok(self.print(sheet, minify, Some(dirs))?.0)
    }

    /// Final pass over the combined stylesheet: lowers modern syntax, adds vendor prefixes, minifies.
    pub fn finish(&self, css: &str, minify: bool) -> Result<String> {
        let css = hoist_imports(css);
        let mut sheet = parse_combined(&css)?;
        let targets = self.targets();
        sheet.minify(MinifyOptions { targets, ..MinifyOptions::default() }).map_err(|e| anyhow!("app.css: {e}"))?;
        let printed = sheet
            .to_css(PrinterOptions { minify, targets, ..PrinterOptions::default() })
            .map_err(|e| anyhow!("app.css: {e}"))?;
        Ok(printed.code)
    }

    /// Prints a stylesheet with its relative `url()`s resolved against `dirs`, or against their own file.
    fn print(
        &self,
        sheet: StyleSheet,
        minify: bool,
        dirs: Option<&[PathBuf]>,
    ) -> Result<(String, lightningcss::css_modules::CssModuleExports)> {
        let printed = sheet
            .to_css(PrinterOptions {
                minify,
                analyze_dependencies: Some(DependencyOptions { remove_imports: false }),
                ..PrinterOptions::default()
            })
            .map_err(|e| anyhow!("{e}"))?;
        let mut code = printed.code;
        for dependency in printed.dependencies.unwrap_or_default() {
            let (placeholder, url) = match dependency {
                Dependency::Url(url) => {
                    let own = self.root.join(&url.loc.file_path).parent().map(Path::to_path_buf).into_iter().collect();
                    let resolved =
                        self.asset(&url.url, dirs.map(<[PathBuf]>::to_vec).unwrap_or(own), &url.loc.file_path)?;
                    (url.placeholder, resolved)
                }
                Dependency::Import(import) => (import.placeholder, import.url),
            };
            code = code.replace(&placeholder, &css_string(&url));
        }
        Ok((code, printed.exports.unwrap_or_default()))
    }

    /// Copies a relative `url()` target into the build and returns its public URL.
    fn asset(&self, url: &str, dirs: Vec<PathBuf>, stylesheet: &str) -> Result<String> {
        if !is_local(url) {
            return Ok(url.to_owned());
        }
        let split = url.find(['?', '#']).unwrap_or(url.len());
        let (file, suffix) = url.split_at(split);
        let decoded = percent_decode(file);
        let candidates = match decoded.strip_prefix('~') {
            Some(package) => vec![self.node_modules.join(package)],
            None => dirs.iter().map(|dir| dir.join(&decoded)).collect(),
        };
        let Some(path) = candidates.into_iter().find(|path| path.is_file()) else {
            voltrs::log::warn(&format!("cannot resolve url({url}) in {stylesheet}"));
            return Ok(url.to_owned());
        };
        Ok(format!("{}{suffix}", self.media.copy(&path)?))
    }
}

#[cfg(test)]
mod tests;
