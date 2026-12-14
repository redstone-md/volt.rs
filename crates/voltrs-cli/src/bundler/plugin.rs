use super::*;

#[derive(Debug)]
pub(super) struct Shared {
    pub(super) modules: HashMap<String, String>,
    /// The virtual entry of the build.
    pub(super) entry: String,
    /// `'use client'` modules by id, recorded by the Server Components build, which alone sets this.
    pub(super) clients: Option<Mutex<BTreeMap<String, String>>>,
    /// Stylesheets seen while loading, keyed by module id; ordered later by module evaluation order.
    pub(super) css: Mutex<BTreeMap<String, Stylesheet>>,
    pub(super) media: Media,
    pub(super) styles: Arc<Styles>,
    pub(super) fonts: Arc<Fonts>,
    pub(super) root: PathBuf,
    pub(super) root_layout: Option<String>,
    pub(super) preload_fonts: Mutex<Vec<String>>,
    /// Module ids in evaluation order, recorded when the build ends.
    pub(super) order: Mutex<Vec<String>>,
    /// Full messages of load hook errors; rolldown reports only "plugin `volt` threw an error" for them.
    pub(super) failures: Mutex<Vec<String>>,
    /// Whether app modules get the React Refresh transform: development client builds.
    pub(super) refresh: bool,
    /// Ids of the modules instrumented for Fast Refresh.
    pub(super) refreshed: Mutex<HashSet<String>>,
    /// Whether `await`s keep their `AsyncLocalStorage` context: server builds.
    pub(super) async_context: bool,
}

impl Shared {
    /// Appends the recorded load failures to a rolldown error message.
    pub(super) fn explain(&self, message: String) -> String {
        let failures = self.failures.lock().map(|f| f.clone()).unwrap_or_default();
        failures.iter().fold(message, |message, failure| format!("{message}\n{failure}"))
    }
}

#[derive(Debug)]
pub(super) struct VoltPlugin(pub(super) Arc<Shared>);

/// Whether a file extension is one of a JavaScript or TypeScript module.
pub fn is_script(extension: &str) -> bool {
    SCRIPTS.contains(&extension.to_ascii_lowercase().as_str())
}

pub(super) fn strip_query(id: &str) -> &str {
    id.split(['?', '#']).next().unwrap_or(id)
}

pub(super) fn extension(id: &str) -> Option<String> {
    Path::new(strip_query(id)).extension().map(|e| e.to_string_lossy().to_ascii_lowercase())
}

impl VoltPlugin {
    pub(super) fn module(code: impl Into<ArcStr>, side_effects: bool) -> HookLoadReturn {
        Ok(Some(HookLoadOutput {
            code: code.into(),
            map: None,
            side_effects: side_effects.then_some(HookSideEffects::True),
            module_type: Some(ModuleType::Js),
        }))
    }

    /// Copies an imported media file into the static dir and exports its URL and size.
    pub(super) fn media(&self, id: &str, ext: &str) -> HookLoadReturn {
        let path = Path::new(strip_query(id));
        let bytes = std::fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
        let url = self.0.media.add(path, &bytes)?;
        let code = match imagesize::blob_size(&bytes) {
            Ok(size) if !matches!(ext, "woff" | "woff2" | "ttf" | "otf" | "mp4") => {
                let mut image = serde_json::json!({ "src": url, "width": size.width, "height": size.height });
                if let Some(blur) = voltrs::blur_placeholder(&bytes) {
                    image["blurDataURL"] = blur.data_url.into();
                    image["blurWidth"] = blur.width.into();
                    image["blurHeight"] = blur.height.into();
                }
                format!("export default {image};")
            }
            _ => format!("export default {url:?};"),
        };
        Self::module(code, false)
    }

    pub(super) fn stylesheet(&self, id: &str, sheet: Stylesheet) {
        if let Ok(mut css) = self.0.css.lock() {
            css.insert(id.to_owned(), sheet);
        }
    }

    /// Global stylesheets load as empty modules; CSS modules export their scoped class names.
    pub(super) fn css(&self, id: &str) -> HookLoadReturn {
        let id = strip_query(id);
        let path = Path::new(id);
        if !crate::styles::is_module(path) {
            self.stylesheet(id, Stylesheet::File(path.to_path_buf()));
            return Self::module("", true);
        }
        let module = self.0.styles.module(path)?;
        self.stylesheet(id, Stylesheet::Compiled(module.css.clone()));
        // Importing a CSS module includes its CSS even when no class is used, so it must not be tree-shaken.
        Self::module(css_module_code(&module), true)
    }

    pub(super) fn load_module(&self, args: &HookLoadArgs<'_>) -> HookLoadReturn {
        if let Some(name) = args.id.strip_prefix('\0')
            && let Some(code) = self.0.modules.get(name)
        {
            return Self::module(code.clone(), true);
        }
        if let Some(key) = args.id.strip_prefix('\0').and_then(|id| id.strip_prefix(FONT_MODULE)) {
            let font = self.0.fonts.get(key).with_context(|| format!("unknown font {key}"))?;
            self.stylesheet(args.id, Stylesheet::Compiled(font.css.clone()));
            return Self::module("", true);
        }
        match extension(args.id).as_deref() {
            Some(ext) if crate::styles::is_stylesheet(ext) => self.css(args.id),
            Some(ext) if MEDIA.contains(&ext) => self.media(args.id, ext),
            _ => Ok(None),
        }
    }

    /// Font files declared by the root layout and the modules it imports.
    pub(super) fn root_fonts(&self, ctx: &PluginContext) -> Vec<String> {
        let Some(root) = &self.0.root_layout else { return Vec::new() };
        let prefix = format!("\0{FONT_MODULE}");
        let mut files: Vec<String> = Vec::new();
        for id in execution_order(ctx, root, false) {
            if let Some(font) = id.strip_prefix(&prefix).and_then(|key| self.0.fonts.get(key)) {
                for file in &font.preload {
                    if !files.contains(file) {
                        files.push(file.clone());
                    }
                }
            }
        }
        files
    }
}

impl Plugin for VoltPlugin {
    fn name(&self) -> Cow<'static, str> {
        Cow::Borrowed("volt")
    }

    fn register_hook_usage(&self) -> HookUsage {
        HookUsage::ResolveId | HookUsage::Load | HookUsage::Transform | HookUsage::BuildEnd
    }

    async fn resolve_id(&self, ctx: &PluginContext, args: &HookResolveIdArgs<'_>) -> HookResolveIdReturn {
        if self.0.modules.contains_key(args.specifier) || args.specifier.starts_with(FONT_MODULE) {
            return Ok(Some(HookResolveIdOutput { id: format!("\0{}", args.specifier).into(), ..Default::default() }));
        }
        let virtual_importer = args.importer.is_some_and(|i| i.starts_with('\0'));
        if virtual_importer && !args.specifier.starts_with('.') {
            let anchor = to_slash(&self.0.root.join("package.json"));
            let resolved = ctx
                .resolve(args.specifier, Some(&anchor), None)
                .await?
                .map_err(|e| anyhow!("cannot resolve `{}`: {e:?}", args.specifier))?;
            return Ok(Some(HookResolveIdOutput { id: resolved.id.as_str().into(), ..Default::default() }));
        }
        Ok(None)
    }

    async fn load(&self, _ctx: SharedLoadPluginContext, args: &HookLoadArgs<'_>) -> HookLoadReturn {
        let result = self.load_module(args);
        if let Err(error) = &result
            && let Ok(mut failures) = self.0.failures.lock()
        {
            failures.push(format!("{error:#}"));
        }
        result
    }

    async fn transform(&self, _ctx: SharedTransformPluginContext, args: &HookTransformArgs<'_>) -> HookTransformReturn {
        if args.id.starts_with('\0') || !extension(args.id).is_some_and(|ext| SCRIPTS.contains(&ext.as_str())) {
            return Ok(None);
        }
        let id = strip_query(args.id);
        if let Some(clients) = &self.0.clients
            && let Some(names) = client_exports(id, args.code)?
        {
            let reference = client_id(&self.0.root, id);
            if let Ok(mut clients) = clients.lock() {
                clients.insert(reference.clone(), id.to_owned());
            }
            return Ok(Some(HookTransformOutput { code: Some(client_stub(&reference, &names)), ..Default::default() }));
        }
        let kept = stylesheet_imports(id, args.code);
        let mut transformed = match crate::fonts::transform(&self.0.fonts, id, args.code)? {
            Some(mut transformed) => {
                transformed.code.push_str(&kept);
                Some(transformed)
            }
            None if kept.is_empty() => None,
            None => {
                let mut magic = MagicString::new(args.code);
                magic.append(kept);
                let map = magic.source_map(SourceMapOptions {
                    source: id.into(),
                    include_content: true,
                    ..Default::default()
                });
                Some(crate::fonts::Transformed { code: magic.to_string(), map })
            }
        };
        if self.0.async_context && crate::async_context::applies(&self.0.root, id) {
            let code = transformed.as_ref().map_or(args.code.as_str(), |t| t.code.as_str());
            if let Some(rewritten) = crate::async_context::instrument(id, code) {
                let map = match &transformed {
                    Some(previous) => rolldown_sourcemap::collapse_sourcemaps(&[&previous.map, &rewritten.map]),
                    None => rewritten.map,
                };
                transformed = Some(crate::fonts::Transformed { code: rewritten.code, map });
            }
        }
        if self.0.refresh && crate::refresh::is_app_module(&self.0.root, id) {
            let module = crate::refresh::module_id(&self.0.root, id);
            let code = transformed.as_ref().map_or(args.code.as_str(), |t| t.code.as_str());
            if let Some(instrumented) = crate::refresh::instrument(id, code, &module) {
                let map = match &transformed {
                    Some(previous) => rolldown_sourcemap::collapse_sourcemaps(&[&previous.map, &instrumented.map]),
                    None => instrumented.map,
                };
                if let Ok(mut refreshed) = self.0.refreshed.lock() {
                    refreshed.insert(args.id.to_owned());
                }
                transformed = Some(crate::fonts::Transformed { code: instrumented.code, map });
            }
        }
        Ok(transformed.map(|transformed| HookTransformOutput {
            code: Some(transformed.code),
            map: transformed.map.into(),
            ..Default::default()
        }))
    }

    async fn build_end(&self, ctx: &PluginContext, _args: Option<&HookBuildEndArgs<'_>>) -> HookNoopReturn {
        let fonts = self.root_fonts(ctx);
        if let Ok(mut preload) = self.0.preload_fonts.lock() {
            *preload = fonts;
        }
        let order = execution_order(ctx, &format!("\0{}", self.0.entry), true);
        if let Ok(mut recorded) = self.0.order.lock() {
            *recorded = order;
        }
        Ok(())
    }
}
