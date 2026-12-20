use super::*;

impl<'a> Bundle<'a> {
    pub(super) fn shared(&self, client: bool) -> Arc<Shared> {
        let entry = if client { CLIENT_ENTRY } else { SERVER_ENTRY };
        self.shared_with(client, self.modules(client), entry, false)
    }

    /// `rsc`: the Server Components build, which replaces `'use client'` modules with client references.
    pub(super) fn shared_with(
        &self,
        client: bool,
        modules: HashMap<String, String>,
        entry: &str,
        rsc: bool,
    ) -> Arc<Shared> {
        // The App Router root layout wraps every app page; `_app` plays that role in the Pages Router.
        let root_layout = self
            .routes
            .iter()
            .find_map(|route| match &route.kind {
                Kind::App => route.segments.first()?.layout.as_ref(),
                Kind::Pages { app } => Some(app),
            })
            .and_then(|module| match module {
                Module::File(path) => Some(to_slash(path)),
                Module::Builtin(_) => None,
            });
        Arc::new(Shared {
            modules,
            entry: entry.to_owned(),
            clients: rsc.then(Mutex::default),
            css: Mutex::default(),
            media: self.assets.media.clone(),
            styles: self.assets.styles.clone(),
            fonts: self.assets.fonts.clone(),
            root: self.project.root.clone(),
            root_layout,
            preload_fonts: Mutex::default(),
            order: Mutex::default(),
            failures: Mutex::default(),
            refresh: client && self.dev,
            refreshed: Mutex::default(),
            async_context: !client && crate::async_context::used(&self.project.root),
        })
    }

    pub(super) fn options(&self, entry: &str, client: bool) -> BundlerOptions {
        let build = &self.project.config.build;
        let env = if self.dev { "development" } else { "production" };
        let mut define: Vec<(String, String)> = vec![("process.env.NODE_ENV".into(), format!("{env:?}"))];
        define.extend(crate::env::public().into_iter().map(|(k, v)| (format!("process.env.{k}"), format!("{v:?}"))));
        if client {
            // Browsers have no `process`: a name without a define of its own, an unset `VOLT_PUBLIC_*` say, reads
            // as `undefined` instead of throwing. A whole `process.env.NAME` is replaced before its `process.env`
            // part, so the inlined names are kept.
            define.push(("process.env".into(), "{}".into()));
        }
        let config = &self.project.config;
        let optimize_images = config.images.optimize && !voltrs::config::is_export();
        define.extend([
            ("process.env.__VOLT_BASE_PATH__".to_owned(), format!("{:?}", config.base_path())),
            ("process.env.__VOLT_TRAILING_SLASH__".to_owned(), build.trailing_slash.to_string()),
            ("process.env.__VOLT_IMAGE_OPTIMIZATION__".to_owned(), optimize_images.to_string()),
            ("process.env.__VOLT_LOCALES__".to_owned(), format!("{:?}", config.i18n.locales.join(","))),
            ("process.env.__VOLT_DEFAULT_LOCALE__".to_owned(), format!("{:?}", config.default_locale())),
            ("process.env.__VOLT_IMAGES__".to_owned(), image_settings(&config.images)),
            (
                "process.env.__VOLT_ASYNC_CONTEXT__".to_owned(),
                (!client && crate::async_context::used(&self.project.root)).to_string(),
            ),
        ]);
        define.extend(build.define.iter().map(|(k, v)| (k.clone(), v.clone())));
        let sdk = to_slash(&self.project.sdk_file());
        let mut alias: Vec<(String, Vec<Option<String>>)> =
            COMPAT.iter().map(|(from, to)| ((*from).to_owned(), vec![Some((*to).to_owned())])).collect();
        alias.push(("@volt/api".into(), vec![Some(sdk)]));
        for (from, to) in &build.aliases {
            let target = if to.starts_with('.') { to_slash(&self.project.root.join(to)) } else { to.clone() };
            alias.push((from.clone(), vec![Some(target)]));
        }
        let minify = client && build.minify && !self.dev;
        // Development client builds emit one file per module under a stable name, so Fast Refresh can import
        // the new code of a changed module alone while its imports keep resolving to the loaded instances.
        let modular = client && self.dev;
        let names = if modular { "[name].js" } else { "[name]-[hash].js" };
        BundlerOptions {
            input: Some(vec![InputItem {
                name: Some(if client { "main" } else { "server" }.into()),
                import: entry.into(),
            }]),
            cwd: Some(self.project.root.clone()),
            platform: Some(Platform::Browser),
            format: Some(if client { OutputFormat::Esm } else { OutputFormat::Iife }),
            dir: Some(to_slash(&self.project.static_dir().join("js"))),
            entry_filenames: Some(names.to_string().into()),
            chunk_filenames: Some(names.to_string().into()),
            preserve_modules: modular.then_some(true),
            minify: Some(if minify { RawMinifyOptions::Bool(true) } else { RawMinifyOptions::DeadCodeEliminationOnly }),
            sourcemap: (client && (self.dev || build.sourcemap)).then_some(SourceMapType::File),
            define: Some(define.into_iter().collect()),
            resolve: Some(ResolveOptions {
                alias: Some(alias),
                modules: Some(vec!["node_modules".into(), to_slash(&self.project.node_modules())]),
                ..Default::default()
            }),
            code_splitting: (!client).then_some(rolldown::CodeSplittingMode::Bool(false)),
            tsconfig: Some(rolldown::TsConfig::Auto(true)),
            ..Default::default()
        }
    }
}
