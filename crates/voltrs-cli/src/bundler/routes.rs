use super::*;

/// Writes the JavaScript of a route module: imports of every file and the segment tree referencing them.
pub(super) struct RouteWriter<'b, 'a> {
    pub(super) bundle: &'b Bundle<'a>,
    pub(super) imports: String,
    pub(super) names: usize,
}

impl<'b, 'a> RouteWriter<'b, 'a> {
    pub(super) fn new(bundle: &'b Bundle<'a>) -> Self {
        Self { bundle, imports: String::new(), names: 0 }
    }

    pub(super) fn name(&mut self) -> String {
        self.names += 1;
        format!("m{}", self.names - 1)
    }

    pub(super) fn module(&mut self, module: &Module) -> String {
        let name = self.name();
        self.imports.push_str(&Bundle::import(module, &name));
        name
    }

    /// `[{ layout: m0, slots: { team: { key, default, routes: { id: { segments, page } } } } }, ...]`
    pub(super) fn segments(&mut self, segments: &[Segment]) -> String {
        let items: Vec<String> = segments
            .iter()
            .map(|segment| {
                let mut fields: Vec<String> = segment
                    .modules()
                    .into_iter()
                    .filter_map(|(key, m)| m.map(|m| format!("{key}: {}", self.module(m))))
                    .collect();
                fields.push(format!("path: {}", serde_json::json!(segment.path)));
                fields.extend(self.bundle.files_field(&segment.files, &segment.path));
                if !segment.slots.is_empty() {
                    let slots: Vec<String> = segment.slots.iter().map(|slot| self.slot(slot)).collect();
                    fields.push(format!("slots: {{ {} }}", slots.join(", ")));
                }
                format!("{{ {} }}", fields.join(", "))
            })
            .collect();
        format!("[{}]", items.join(", "))
    }

    pub(super) fn slot(&mut self, slot: &Slot) -> String {
        let default = match &slot.default {
            Some(module) => self.module(module),
            None => "null".into(),
        };
        let routes: Vec<String> = slot
            .routes
            .iter()
            .map(|route| {
                let segments = self.segments(&route.segments);
                format!("{:?}: {{ segments: {segments}, page: {} }}", route.id, self.module(&route.page))
            })
            .collect();
        format!("{:?}: {{ key: {:?}, default: {default}, routes: {{ {} }} }}", slot.name, slot.key, routes.join(", "))
    }
}

impl<'a> Bundle<'a> {
    pub(super) fn scripts(&self) -> (String, String) {
        let mut imports = String::new();
        let mut table = Vec::new();
        for (index, handler) in self.handlers.iter().enumerate() {
            imports.push_str(&Self::import(&Module::File(handler.file.clone()), &format!("handler{index}")));
            let module = if handler.image { format!("imageRoute(handler{index})") } else { format!("handler{index}") };
            table.push(format!("{:?}: {module}", handler.id));
        }
        if self.handlers.iter().any(|handler| handler.image) {
            imports.push_str("import { imageRoute } from \"volt-rs/internal/handlers\";\n");
        }
        let middleware = match &self.middleware {
            Some(middleware) => {
                imports.push_str(&Self::import(&Module::File(middleware.file.clone()), "middleware"));
                "middleware"
            }
            None => "undefined",
        };
        let instrumentation = match &self.instrumentation {
            Some(file) => {
                imports.push_str(&Self::import(&Module::File(file.clone()), "instrumentation"));
                "instrumentation"
            }
            None => "undefined",
        };
        let options = format!("middleware: {middleware}, instrumentation: {instrumentation}");
        (imports, format!("handlers: {{ {} }}, {options}", table.join(", ")))
    }

    /// Names of the code-defined metadata routes, for the manifest.
    pub fn metadata_routes(&self) -> Vec<String> {
        self.metadata_routes.iter().map(|(route, _)| route.name().to_owned()).collect()
    }

    /// Imports a route module as the namespace `name`.
    pub(super) fn import(module: &Module, name: &str) -> String {
        match module {
            Module::File(path) => format!("import * as {name} from {:?};\n", to_slash(path)),
            Module::Builtin(export) => format!(
                "import {{ {export} as {name}_c, notFoundMetadata as {name}_m }} from \"volt-rs/internal/defaults\";\nconst {name} = {{ default: {name}_c{} }};\n",
                if *export == "NotFound" { format!(", metadata: {name}_m") } else { String::new() }
            ),
        }
    }

    /// Virtual module of a route; its last path segment becomes the chunk name.
    pub(super) fn route_key(&self, index: usize) -> String {
        let name = |id: &str| -> String {
            let words: Vec<String> =
                id.split(|c: char| !c.is_ascii_alphanumeric()).filter(|s| !s.is_empty()).map(str::to_owned).collect();
            if words.is_empty() { "home".to_owned() } else { words.join("-") }
        };
        let own = name(&self.routes[index].id);
        let taken = self.routes[..index].iter().any(|r| name(&r.id) == own);
        // Names never contain `_`, so a numbered key cannot collide with another route's name.
        if taken { format!("volt:route/{own}_{index}") } else { format!("volt:route/{own}") }
    }

    /// Imports only the default export, so tree-shaking drops server-only data functions from browser chunks.
    pub(super) fn import_default(module: &Module, name: &str) -> String {
        match module {
            Module::File(path) => {
                format!("import {name}_d from {:?};\nconst {name} = {{ default: {name}_d }};\n", to_slash(path))
            }
            Module::Builtin(_) => Self::import(module, name),
        }
    }

    /// Virtual module of a route's segments without its page: what client navigations render
    /// while the page's data and chunk load.
    pub(super) fn shell_key(&self, index: usize) -> String {
        self.route_key(index).replacen("volt:route/", "volt:shell/", 1)
    }

    /// `files: {...}` of a route module: metadata from the files of a segment at `path`.
    pub(super) fn files_field(&self, files: &[crate::metadata::File], path: &[String]) -> Option<String> {
        let manifest = path
            .is_empty()
            .then(|| self.metadata_routes.iter().find(|(r, _)| *r == voltrs::seo::MetadataRoute::Manifest))
            .flatten()
            .map(|(route, _)| *route);
        crate::metadata::head(files, self.project.config.base_path(), manifest).map(|head| format!("files: {head}"))
    }

    /// Route modules: `{ segments, page }`, with `page: null` for a navigation shell.
    pub(super) fn route_module(&self, route: &Route, client: bool, with_page: bool) -> String {
        let mut writer = RouteWriter::new(self);
        let segments = writer.segments(&route.segments);
        let shell = match &route.kind {
            Kind::App => {
                let mut fields = vec![format!("path: {}", serde_json::json!(route.path))];
                fields.extend(self.files_field(&route.files, &route.path));
                fields.extend(route.global_error.as_ref().map(|m| format!("globalError: {}", writer.module(m))));
                format!("{}, ", fields.join(", "))
            }
            Kind::Pages { app } => format!("kind: \"pages\", app: {}, ", writer.module(app)),
        };
        let page = if !with_page {
            "null".to_owned()
        } else if client && route.is_pages() {
            let name = writer.name();
            writer.imports.push_str(&Self::import_default(&route.page, &name));
            name
        } else {
            writer.module(&route.page)
        };
        format!("{}export default {{ {shell}segments: {segments}, page: {page} }};\n", writer.imports)
    }

    pub(super) fn modules(&self, client: bool) -> HashMap<String, String> {
        let mut modules: HashMap<String, String> = self
            .routes
            .iter()
            .enumerate()
            .map(|(i, route)| {
                let module = if self.rsc.is_some() && !route.is_pages() {
                    self.route_shape(route, !client)
                } else {
                    self.route_module(route, client, true)
                };
                (self.route_key(i), module)
            })
            .collect();
        let lazy: Vec<String> = self
            .routes
            .iter()
            .enumerate()
            .map(|(i, r)| format!("  {:?}: () => import({:?}),", r.id, self.route_key(i)))
            .collect();
        let mut shells = Vec::new();
        for (index, route) in self.routes.iter().enumerate() {
            if client && self.rsc.is_none() && !route.is_pages() && route.segments.iter().any(|s| s.loading.is_some()) {
                modules.insert(self.shell_key(index), self.route_module(route, client, false));
                shells.push(format!("  {:?}: () => import({:?}),", route.id, self.shell_key(index)));
            }
        }
        let refresh = client && self.dev;
        if refresh {
            modules.insert(
                REFRESH_ENTRY.into(),
                format!("import {{ inject }} from {:?};\ninject();\n", crate::refresh::RUNTIME),
            );
        }
        modules.insert(
            CLIENT_ENTRY.into(),
            format!(
                "{}{}import {{ boot }} from \"volt-rs/internal/client\";\nboot({{\n{}\n}}, {{\n{}\n}});\n",
                if refresh { format!("import {REFRESH_ENTRY:?};\n") } else { String::new() },
                self.client_registry(true),
                lazy.join("\n"),
                shells.join("\n")
            ),
        );
        let imports: Vec<String> =
            (0..self.routes.len()).map(|i| format!("import r{i} from {:?};", self.route_key(i))).collect();
        let table: Vec<String> = self.routes.iter().enumerate().map(|(i, r)| format!("  {:?}: r{i},", r.id)).collect();
        let (document_import, document) = match &self.document {
            Some(module) => (Self::import(module, "doc"), "doc"),
            None => (String::new(), "undefined"),
        };
        let mut metadata_imports = String::new();
        let mut metadata = Vec::new();
        for (index, (route, path)) in self.metadata_routes.iter().enumerate() {
            metadata_imports.push_str(&Self::import(&Module::File(path.clone()), &format!("meta{index}")));
            metadata.push(format!("{}: meta{index}", route.name()));
        }
        let (script_imports, scripts) = self.scripts();
        modules.insert(
            SERVER_ENTRY.into(),
            format!(
                "{}import {{ createServer }} from \"volt-rs/internal/server\";\n{}\n{document_import}{metadata_imports}{script_imports}createServer({{\n{}\n}}, {{ document: {document}, metadata: {{ {} }}, {scripts} }});\n",
                self.client_registry(false),
                imports.join("\n"),
                table.join("\n"),
                metadata.join(", ")
            ),
        );
        modules
    }
}
