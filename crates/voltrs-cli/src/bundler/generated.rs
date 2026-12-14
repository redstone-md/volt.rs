use super::*;

/// The `[images]` settings `volt-rs/image` needs to build the same URLs the optimizer accepts.
pub(super) fn image_settings(images: &voltrs::config::ImageConfig) -> String {
    serde_json::json!({
        "deviceSizes": images.device_sizes,
        "imageSizes": images.image_sizes,
        "qualities": images.qualities,
        "remotePatterns": images.remote_patterns,
        "dangerouslyAllowSVG": images.dangerously_allow_svg,
    })
    .to_string()
}

/// Modules reachable from `entry` in ES evaluation order: imports before importers, in source order.
pub(super) fn execution_order(ctx: &PluginContext, entry: &str, dynamic: bool) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut order = Vec::new();
    let mut stack = vec![(entry.to_owned(), false)];
    while let Some((id, expanded)) = stack.pop() {
        if expanded {
            order.push(id);
            continue;
        }
        if !seen.insert(id.clone()) {
            continue;
        }
        stack.push((id.clone(), true));
        if let Some(info) = ctx.get_module_info(&id) {
            let imports =
                info.imported_ids.iter().chain(dynamic.then_some(&info.dynamically_imported_ids).into_iter().flatten());
            let children: Vec<String> = imports.map(|i| i.as_str().to_owned()).collect();
            stack.extend(children.into_iter().rev().filter(|c| !seen.contains(c)).map(|c| (c, false)));
        }
    }
    order
}

/// Bare imports re-adding every stylesheet a module imports with bindings. TypeScript drops imports whose
/// bindings are unused, but importing a stylesheet must include its CSS either way.
pub(super) fn stylesheet_imports(id: &str, code: &str) -> String {
    if ![".css", ".scss", ".sass"].iter().any(|ext| code.contains(ext)) {
        return String::new();
    }
    let source_type = SourceType::from_path(id).unwrap_or_else(|_| SourceType::tsx());
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, code, source_type).parse();
    let mut kept = String::new();
    for statement in &parsed.program.body {
        let Statement::ImportDeclaration(import) = statement else { continue };
        let Some(specifier) = import.source.value.as_str() else { continue };
        if import.import_kind.is_type()
            || import.specifiers.as_ref().is_none_or(|s| s.is_empty())
            || !extension(specifier).is_some_and(|ext| crate::styles::is_stylesheet(&ext))
        {
            continue;
        }
        kept.push_str(&format!("\nimport {specifier:?};"));
    }
    kept
}

/// JavaScript for a CSS module: `export default { local: "scoped composed..." }`.
pub(super) fn css_module_code(module: &CssModule) -> String {
    let mut imports: Vec<String> = Vec::new();
    let mut entries = Vec::new();
    for (local, parts) in &module.exports {
        let mut values = Vec::new();
        for part in parts {
            values.push(match part {
                ClassPart::Name(name) => format!("{name:?}"),
                ClassPart::Import { specifier, name } => {
                    let index = match imports.iter().position(|s| s == specifier) {
                        Some(index) => index,
                        None => {
                            imports.push(specifier.clone());
                            imports.len() - 1
                        }
                    };
                    format!("d{index}[{name:?}]")
                }
            });
        }
        entries.push(format!("  {local:?}: {},", values.join(" + \" \" + ")));
    }
    let mut code: String =
        imports.iter().enumerate().map(|(i, specifier)| format!("import d{i} from {specifier:?};\n")).collect();
    code.push_str(&format!("export default {{\n{}\n}};\n", entries.join("\n")));
    code
}
