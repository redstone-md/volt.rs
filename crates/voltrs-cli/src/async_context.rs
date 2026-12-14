//! Keeps `AsyncLocalStorage` contexts across `await` in the server bundle.
//!
//! QuickJS reports no promise hook around the continuation of an `await`, so the store that was active when a
//! function paused cannot be restored by the engine. Instead, every `await x` in app code and in the volt
//! runtime becomes `__volt_resume(__volt_snapshot(), await __volt_settle(x))`: the context is taken before the
//! pause and put back when the function resumes, whether `x` fulfilled or rejected. `.then` callbacks and timers
//! are bound to their context at run time by `volt-rs/internal/context`.

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::AwaitExpression;
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType, Span};
use string_wizard::{MagicString, SourceMapOptions};

use crate::fonts::Transformed;

/// The runtime module the rewritten code imports its helpers from.
pub const RUNTIME: &str = "volt-rs/internal/context";

const IMPORT: &str = "import { snapshot as __volt_snapshot, resume as __volt_resume, settle as __volt_settle } from ";

/// Whether the app reads the request or keeps async context: only then are `await`s rewritten and `.then`
/// callbacks bound, so apps that do not pay nothing for it. A plain text scan of the project's own sources;
/// a false positive only costs a little speed.
pub fn used(root: &Path) -> bool {
    scan(root, 0)
}

/// What marks a source file as using async context.
fn marks(code: &str) -> bool {
    const APIS: [&str; 6] =
        ["next/headers", "volt-rs/headers", "async_hooks", "volt-rs/async-hooks", "connection(", "unstable_noStore"];
    let after = code.contains("after(") && (code.contains("next/server") || code.contains("volt-rs/server"));
    after || APIS.iter().any(|api| code.contains(api))
}

fn scan(dir: &Path, depth: usize) -> bool {
    const SKIPPED: [&str; 5] = ["node_modules", "target", "dist", "build", "public"];
    let Ok(entries) = std::fs::read_dir(dir) else { return false };
    entries.flatten().any(|entry| {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            depth < 16 && !name.starts_with('.') && !SKIPPED.contains(&name.as_str()) && scan(&path, depth + 1)
        } else {
            let script = path.extension().is_some_and(|ext| crate::bundler::is_script(&ext.to_string_lossy()));
            script && std::fs::read_to_string(&path).is_ok_and(|code| marks(&code))
        }
    })
}

/// Whether a module of the server bundle has its `await`s rewritten: app modules and the volt runtime, except
/// the module that implements the helpers.
pub fn applies(root: &Path, id: &str) -> bool {
    let path = crate::util::to_slash(Path::new(id));
    if path.ends_with("/volt-rs/src/internal/context.js") {
        return false;
    }
    path.contains("/volt-rs/src/") || crate::refresh::is_app_module(root, id)
}

/// Rewrites every `await` of an ES module. Returns `None` when there is none, or for code that does not parse
/// or is not an ES module: rolldown reports the syntax error itself, and CommonJS cannot take the import.
pub fn instrument(path: &str, code: &str) -> Option<Transformed> {
    if !code.contains("await") {
        return None;
    }
    let source_type = SourceType::from_path(path).unwrap_or_else(|_| SourceType::tsx());
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, code, source_type).parse();
    if parsed.fatal_error || parsed.diagnostics.has_errors() || !parsed.module_record.has_module_syntax {
        return None;
    }
    let mut awaits = Awaits(Vec::new());
    awaits.visit_program(&parsed.program);
    if awaits.0.is_empty() {
        return None;
    }
    let mut magic = MagicString::new(code);
    // Visited outermost first, so an inner `await` opens after the outer one at the same offset.
    for (outer, argument) in &awaits.0 {
        magic.append_left(outer.start, "__volt_resume(__volt_snapshot(), ").ok()?;
        magic.append_left(argument.start, "__volt_settle(").ok()?;
        magic.prepend_right(outer.end, "))").ok()?;
    }
    magic.prepend(format!("{IMPORT}{RUNTIME:?};\n"));
    let map = magic.source_map(SourceMapOptions { source: path.into(), include_content: true, ..Default::default() });
    Some(Transformed { code: magic.to_string(), map })
}

/// Spans of each `await` expression and of its argument, in source order.
struct Awaits(Vec<(Span, Span)>);

impl<'a> Visit<'a> for Awaits {
    fn visit_await_expression(&mut self, it: &AwaitExpression<'a>) {
        self.0.push((it.span, it.argument.span()));
        walk::walk_await_expression(self, it);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rewrite(code: &str) -> Option<String> {
        instrument("/app/page.tsx", code).map(|t| t.code)
    }

    #[test]
    fn wraps_each_await_with_a_snapshot() {
        let code = rewrite("export async function f(p) { const a = await p; return await (await g()); }").unwrap();
        assert!(code.starts_with(IMPORT));
        assert!(code.contains("const a = __volt_resume(__volt_snapshot(), await __volt_settle(p));"));
        assert!(code.contains(
            "return __volt_resume(__volt_snapshot(), await __volt_settle((__volt_resume(__volt_snapshot(), \
             await __volt_settle(g())))));"
        ));
    }

    #[test]
    fn leaves_modules_without_await_or_imports() {
        assert_eq!(rewrite("export const awaitable = 1;"), None);
        assert_eq!(rewrite("module.exports = async () => await 1;"), None);
    }

    #[test]
    fn finds_apps_that_use_async_context() {
        assert!(marks("import { cookies } from 'next/headers';"));
        assert!(marks("import { after } from \"next/server\"; after(() => log());"));
        assert!(marks("import { AsyncLocalStorage } from 'node:async_hooks';"));
        assert!(!marks("import { NextResponse } from 'next/server'; export const after = 1;"));
        assert!(!marks("export default function Page() { return null; }"));
    }

    #[test]
    fn applies_to_app_code_and_the_runtime() {
        let root = Path::new("/srv/app");
        assert!(applies(root, "/srv/app/app/page.tsx"));
        assert!(applies(root, "/srv/app/node_modules/volt-rs/src/internal/server.js"));
        assert!(!applies(root, "/srv/app/node_modules/volt-rs/src/internal/context.js"));
        assert!(!applies(root, "/srv/app/node_modules/react-dom/server.js"));
    }
}
