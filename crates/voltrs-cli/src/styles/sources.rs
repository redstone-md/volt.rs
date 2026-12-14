//! Where stylesheets come from: `@import` resolution, Sass files, and the browsers to target.

use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use anyhow::{Result, anyhow};
use lightningcss::bundler::{FileProvider, ResolveResult, SourceProvider};
use lightningcss::printer::PrinterOptions;
use lightningcss::rules::import::ImportRule;
use lightningcss::stylesheet::{ParserOptions, StyleSheet};
use lightningcss::traits::ToCss;

use crate::csstext::{is_remote, rebase_urls};

/// Next.js' default browserslist, used when `package.json` has none.
use super::*;

/// Resolves `@import` like a browser for relative paths and like Node for bare package specifiers.
pub(super) fn resolve(specifier: &str, originating_file: &Path, node_modules: &Path) -> ResolveResult {
    if is_remote(specifier) {
        return ResolveResult::External(specifier.to_owned());
    }
    if specifier.starts_with('.') || specifier.starts_with('/') {
        return originating_file.with_file_name(specifier).into();
    }
    let path = node_modules.join(specifier.trim_start_matches('~'));
    if path.extension().is_none() && !path.is_file() {
        return path.with_extension("css").into();
    }
    path.into()
}

/// The Lightning CSS bundler's view of `@import`s in plain CSS files.
pub(super) struct Imports {
    pub(super) files: FileProvider,
    pub(super) node_modules: PathBuf,
}

impl SourceProvider for Imports {
    type Error = std::io::Error;

    fn read<'a>(&'a self, file: &Path) -> Result<&'a str, Self::Error> {
        self.files.read(file)
    }

    fn resolve(&self, specifier: &str, originating_file: &Path) -> Result<ResolveResult, Self::Error> {
        Ok(resolve(specifier, originating_file, &self.node_modules))
    }
}

/// Files read by the Sass compiler. Partials outside the entry's directory get their relative references
/// rebased onto it, since Sass inlines them as if they were written in the entry.
#[derive(Debug)]
pub(super) struct SassFiles {
    pub(super) entry_dir: PathBuf,
}

impl grass::Fs for SassFiles {
    fn is_dir(&self, path: &Path) -> bool {
        path.is_dir()
    }

    fn is_file(&self, path: &Path) -> bool {
        path.is_file()
    }

    fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
        let bytes = std::fs::read(path)?;
        let prefix = path.parent().map(|dir| crate::util::relative(&self.entry_dir, dir)).unwrap_or_default();
        if prefix.is_empty() {
            return Ok(bytes);
        }
        Ok(rebase_urls(&String::from_utf8_lossy(&bytes), &format!("{prefix}/")).into_bytes())
    }
}

/// Wraps inlined CSS in the layer, `@supports` and media conditions of the `@import` that pulled it in.
pub(super) fn conditioned(import: &ImportRule, css: String) -> Result<String> {
    let options = PrinterOptions::default;
    let mut css = css;
    if !import.media.media_queries.is_empty() {
        css = format!("@media {} {{\n{css}\n}}", import.media.to_css_string(options())?);
    }
    if let Some(supports) = &import.supports {
        css = format!("@supports {} {{\n{css}\n}}", supports.to_css_string(options())?);
    }
    match &import.layer {
        Some(Some(name)) => css = format!("@layer {} {{\n{css}\n}}", name.to_css_string(options())?),
        Some(None) => css = format!("@layer {{\n{css}\n}}"),
        None => {}
    }
    Ok(css)
}

pub(super) fn css_string(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\a ")
}

/// Parses the combined stylesheet, skipping invalid rules like a browser but reporting each one.
pub(super) fn parse_combined(css: &str) -> Result<StyleSheet<'_>> {
    let warnings = Arc::new(RwLock::new(Vec::new()));
    let options = ParserOptions {
        filename: "app.css".into(),
        error_recovery: true,
        warnings: Some(warnings.clone()),
        ..ParserOptions::default()
    };
    let sheet = StyleSheet::parse(css, options).map_err(|e| anyhow!("app.css: {e}"))?;
    if let Ok(warnings) = warnings.read() {
        for warning in warnings.iter() {
            voltrs::log::warn(&format!("dropped invalid css: {}", warning.kind));
        }
    }
    Ok(sheet)
}

pub(super) fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(byte) = input.get(i + 1..i + 3).and_then(|hex| u8::from_str_radix(hex, 16).ok())
        {
            out.push(byte);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Browserslist queries from `package.json`'s `browserslist` field, or Next.js' defaults.
pub(super) fn browserslist(root: &Path) -> Vec<String> {
    let field = std::fs::read_to_string(root.join("package.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|package| package.get("browserslist").cloned());
    let queries: Vec<String> = match field {
        Some(serde_json::Value::String(query)) => vec![query],
        Some(serde_json::Value::Array(items)) => items.iter().filter_map(|q| q.as_str().map(str::to_owned)).collect(),
        Some(serde_json::Value::Object(envs)) => envs
            .get("production")
            .and_then(|q| q.as_array())
            .map(|items| items.iter().filter_map(|q| q.as_str().map(str::to_owned)).collect())
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    if queries.is_empty() { DEFAULT_BROWSERS.iter().map(|q| (*q).to_owned()).collect() } else { queries }
}
