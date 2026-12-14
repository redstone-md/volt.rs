//! React Server Components (`[build] rsc = true`): the Server Components bundle, built first with the
//! `react-server` condition, and the `'use client'` modules it hands to the server and browser bundles.

use oxc_ast::ast::Declaration;

use super::*;

pub(super) const RSC_ENTRY: &str = "volt:rsc";

/// What the Server Components build leaves for the server and client builds.
pub struct RscBuild {
    /// The IIFE that installs `globalThis.__VOLT_RSC__`, evaluated before the server bundle.
    pub(super) code: String,
    /// `'use client'` modules by id: their absolute paths.
    pub(super) clients: BTreeMap<String, String>,
    /// Stylesheets imported by Server Components, in evaluation order, keyed by module id.
    pub(super) css: Vec<(String, Stylesheet)>,
    pub(super) fonts: Vec<String>,
}

/// The id a client reference names a module by: stable across builds and the same in every bundle.
pub(super) fn client_id(root: &Path, path: &str) -> String {
    let relative = Path::new(path).strip_prefix(root).map(to_slash).unwrap_or_else(|_| path.to_owned());
    hash(relative.as_bytes())
}

/// Export names of a module that starts with the `'use client'` directive, else `None`.
pub(super) fn client_exports(id: &str, code: &str) -> Result<Option<Vec<String>>> {
    if !code.contains("use client") {
        return Ok(None);
    }
    let source_type = SourceType::from_path(id).unwrap_or_else(|_| SourceType::tsx());
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, code, source_type).parse();
    if !parsed.program.directives.iter().any(|d| d.directive.as_str() == "use client") {
        return Ok(None);
    }
    let mut names = Vec::new();
    for statement in &parsed.program.body {
        match statement {
            Statement::ExportDefaultDeclaration(_) => names.push("default".to_owned()),
            Statement::ExportDeclaration(export) => match &export.declaration {
                Declaration::VariableDeclaration(variables) => {
                    for declarator in &variables.declarations {
                        names.extend(declarator.id.get_binding_identifiers().iter().map(|b| b.name.to_string()));
                    }
                }
                declaration if declaration.is_typescript_syntax() => {}
                declaration => names.extend(declaration.id().map(|id| id.name.to_string())),
            },
            Statement::ExportNamedDeclaration(export) if !export.export_kind.is_type() => {
                let values = export.specifiers.iter().filter(|s| !s.export_kind.is_type());
                names.extend(values.map(|s| s.exported.name().to_string()));
            }
            Statement::ExportFromDeclaration(export) if !export.export_kind.is_type() => {
                let values = export.specifiers.iter().filter(|s| !s.export_kind.is_type());
                names.extend(values.map(|s| s.exported.name().to_string()));
            }
            Statement::ExportAllDeclaration(export) if !export.export_kind.is_type() => match &export.exported {
                Some(name) => names.push(name.name().to_string()),
                None => {
                    return Err(anyhow!(
                        "{id}: `export *` cannot be used in a 'use client' module, whose exports must be listed"
                    ));
                }
            },
            _ => {}
        }
    }
    names.dedup();
    Ok(Some(names))
}

/// The module a Server Component imports in place of a `'use client'` module: a client reference per export.
pub(super) fn client_stub(id: &str, names: &[String]) -> String {
    let mut code = format!(
        "import {{ registerClientReference }} from \"react-server-dom-webpack/server.edge\";\n\
         const reference = (name) => registerClientReference(function () {{\n  \
         throw new Error(`${{name}} is exported by a 'use client' module: it cannot be called from a Server Component`);\n\
         }}, {id:?}, name);\n"
    );
    for (index, name) in names.iter().enumerate() {
        code.push_str(&format!("const r{index} = reference({name:?});\nexport {{ r{index} as {name:?} }};\n"));
    }
    code
}

impl<'a> Bundle<'a> {
    /// Builds the Server Components bundle and records its `'use client'` modules for the other builds.
    pub async fn build_rsc(&mut self) -> Result<()> {
        self.check_flight_package()?;
        let mut modules = HashMap::new();
        let mut imports = String::new();
        let mut table = Vec::new();
        for (index, route) in self.routes.iter().enumerate().filter(|(_, r)| !r.is_pages()) {
            modules.insert(self.route_key(index), self.route_module(route, false, true));
            imports.push_str(&format!("import r{index} from {:?};\n", self.route_key(index)));
            table.push(format!("  {:?}: r{index},", route.id));
        }
        modules.insert(
            RSC_ENTRY.into(),
            format!(
                "import {{ installRsc }} from \"volt-rs/internal/rsc\";\n{imports}installRsc({{\n{}\n}});\n",
                table.join("\n")
            ),
        );
        let shared = self.shared_with(false, modules, RSC_ENTRY, true);
        let mut options = self.options(RSC_ENTRY, false);
        if let Some(resolve) = options.resolve.as_mut() {
            resolve.condition_names = Some(vec!["react-server".into()]);
        }
        let assets = self.run(options, shared.clone(), false).await?;
        let code = assets
            .iter()
            .find_map(|a| match a {
                Output::Chunk(chunk) => Some(chunk.code.clone()),
                Output::Asset(_) => None,
            })
            .context("the Server Components bundle produced no chunk")?;
        let clients = shared.clients.as_ref().and_then(|c| c.lock().ok().map(|c| c.clone())).unwrap_or_default();
        let css = ordered_css(&shared);
        let fonts = shared.preload_fonts.lock().map(|f| f.clone()).unwrap_or_default();
        self.rsc = Some(RscBuild { code, clients, css, fonts });
        Ok(())
    }

    /// The Flight renderer must be installed, in the version of React: they share internals.
    fn check_flight_package(&self) -> Result<()> {
        let modules = self.project.node_modules();
        let version = |name: &str| -> Option<String> {
            let text = std::fs::read_to_string(modules.join(name).join("package.json")).ok()?;
            let json: serde_json::Value = serde_json::from_str(&text).ok()?;
            json["version"].as_str().map(str::to_owned)
        };
        let react = version("react").unwrap_or_else(|| "latest".into());
        match version("react-server-dom-webpack") {
            Some(flight) if flight == react || react == "latest" => Ok(()),
            Some(flight) => Err(anyhow!(
                "`[build] rsc = true`: react-server-dom-webpack {flight} does not match react {react}; \
                 run `npm install react-server-dom-webpack@{react}`"
            )),
            None => Err(anyhow!(
                "`[build] rsc = true` needs react-server-dom-webpack in the version of react: \
                 run `npm install react-server-dom-webpack@{react}`"
            )),
        }
    }

    /// `import * as c0 from "..."` (server) or `"id": () => import("...")` (browser) per `'use client'` module,
    /// and the call registering them, for the server and client entries.
    pub(super) fn client_registry(&self, client: bool) -> String {
        let Some(rsc) = &self.rsc else { return String::new() };
        let mut code = String::from("import { registerClients } from \"volt-rs/internal/webpack\";\n");
        let flight = if client { "flight-browser" } else { "flight-server" };
        code.push_str(&format!("import \"volt-rs/internal/{flight}\";\n"));
        let mut table = Vec::new();
        for (index, (id, path)) in rsc.clients.iter().enumerate() {
            if client {
                table.push(format!("  {id:?}: () => import({path:?}),"));
            } else {
                code.push_str(&format!("import * as c{index} from {path:?};\n"));
                table.push(format!("  {id:?}: c{index},"));
            }
        }
        code.push_str(&format!("registerClients({{\n{}\n}});\n", table.join("\n")));
        code
    }

    /// The route module the browser and server bundles hold for an App Router route with Server Components:
    /// which files each segment has, the payload carrying what they render.
    pub(super) fn route_shape(&self, route: &Route, server: bool) -> String {
        if server {
            return format!("export default globalThis.__VOLT_RSC__.routes[{:?}];\n", route.id);
        }
        let segments: Vec<String> = route
            .segments
            .iter()
            .map(|segment| {
                let mut fields: Vec<String> = segment
                    .modules()
                    .into_iter()
                    .filter(|(_, m)| m.is_some())
                    .map(|(k, _)| format!("{k}: true"))
                    .collect();
                fields.push(format!("path: {}", serde_json::json!(segment.path)));
                format!("{{ {} }}", fields.join(", "))
            })
            .collect();
        let global_error = if route.global_error.is_some() { "globalError: true, " } else { "" };
        format!(
            "export default {{ path: {}, {global_error}segments: [{}], page: true }};\n",
            serde_json::json!(route.path),
            segments.join(", ")
        )
    }
}

/// Stylesheets of a build in module evaluation order, then any the order missed.
pub(super) fn ordered_css(shared: &Shared) -> Vec<(String, Stylesheet)> {
    let mut collected = shared.css.lock().map(|c| c.clone()).unwrap_or_default();
    let order = shared.order.lock().map(|o| o.clone()).unwrap_or_default();
    let mut css = Vec::new();
    for id in &order {
        let id = strip_query(id);
        if let Some(sheet) = collected.remove(id) {
            css.push((id.to_owned(), sheet));
        }
    }
    css.extend(collected);
    css
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exports(code: &str) -> Option<Vec<String>> {
        client_exports("/app/x.tsx", code).unwrap()
    }

    #[test]
    fn finds_the_exports_of_client_modules() {
        assert_eq!(exports("export default function A() {}"), None);
        assert_eq!(exports("const a = 'use client';\nexport default a;"), None);
        let code = "// comment\n'use client';\nexport default function A() {}\nexport const b = 1, { c, d: e } = {};\n\
                    export function F() {}\nexport class G {}\nexport type T = string;\nexport interface I {}\n\
                    const h = 1;\nexport { h as \"h-1\", type T as U };\nexport { x } from \"./x\";\nexport * as ns from \"./y\";";
        assert_eq!(exports(code).unwrap(), ["default", "b", "c", "e", "F", "G", "h-1", "x", "ns"]);
        assert!(client_exports("/app/x.ts", "'use client';\nexport * from './y';").is_err());
    }

    #[test]
    fn stubs_name_the_module_and_export() {
        let stub = client_stub("abc", &["default".into(), "a-b".into()]);
        assert!(stub.contains("registerClientReference"));
        assert!(stub.contains("}, \"abc\", name);"));
        assert!(stub.contains("export { r0 as \"default\" };"));
        assert!(stub.contains("export { r1 as \"a-b\" };"));
    }

    #[test]
    fn ids_do_not_depend_on_the_project_location() {
        let a = client_id(Path::new("/a"), "/a/app/counter.tsx");
        assert_eq!(a, client_id(Path::new("/b/c"), "/b/c/app/counter.tsx"));
        assert_ne!(a, client_id(Path::new("/a"), "/a/app/other.tsx"));
    }
}
