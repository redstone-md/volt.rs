use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::{FnArg, ItemFn, LitStr, Pat, ReturnType, Type, parse2, spanned::Spanned};

pub enum Kind {
    Action,
    Loader,
    Sitemap,
    Api(&'static str),
}

struct Signature {
    item: ItemFn,
    ctx: Option<bool>,
    input: Option<Type>,
    output: Option<Type>,
}

impl Signature {
    fn parse(item: ItemFn) -> syn::Result<Self> {
        let mut ctx = None;
        let mut input = None;
        for arg in &item.sig.inputs {
            let FnArg::Typed(typed) = arg else {
                return Err(syn::Error::new(arg.span(), "methods are not supported, use a free function"));
            };
            if !matches!(*typed.pat, Pat::Ident(_) | Pat::Wild(_)) {
                return Err(syn::Error::new(typed.pat.span(), "use a plain identifier"));
            }
            if is_ctx(&typed.ty) {
                if ctx.is_some() || input.is_some() {
                    return Err(syn::Error::new(typed.span(), "`Ctx` must be the first argument"));
                }
                ctx = Some(matches!(*typed.ty, Type::Reference(_)));
            } else if input.replace((*typed.ty).clone()).is_some() {
                return Err(syn::Error::new(typed.span(), "accepts at most one input; wrap fields in a struct"));
            }
        }
        let output = match &item.sig.output {
            ReturnType::Type(_, ty) => Some((**ty).clone()),
            ReturnType::Default => None,
        };
        Ok(Self { item, ctx, input, output })
    }

    fn call(&self, input: Option<TokenStream>) -> TokenStream {
        let name = &self.item.sig.ident;
        let mut args = Vec::new();
        match self.ctx {
            Some(true) => args.push(quote!(&ctx)),
            Some(false) => args.push(quote!(ctx)),
            None => {}
        }
        args.extend(input);
        let call = quote!(#name(#(#args),*));
        if self.item.sig.asyncness.is_some() { quote!(#call.await) } else { call }
    }

    fn output(&self, what: &str) -> syn::Result<&Type> {
        self.output
            .as_ref()
            .ok_or_else(|| syn::Error::new(self.item.sig.span(), format!("{what} must return `Result<T>`")))
    }
}

fn is_ctx(ty: &Type) -> bool {
    match ty {
        Type::Path(path) => path.path.segments.last().is_some_and(|s| s.ident == "Ctx"),
        Type::Reference(reference) => is_ctx(&reference.elem),
        _ => false,
    }
}

pub fn expand(kind: Kind, args: TokenStream, item: TokenStream) -> TokenStream {
    let result = parse2::<ItemFn>(item).and_then(Signature::parse).and_then(|sig| match kind {
        Kind::Action => action(args, sig),
        Kind::Loader => loader(args, sig),
        Kind::Sitemap => sitemap(&args, sig),
        Kind::Api(method) => api(method, args, sig),
    });
    result.unwrap_or_else(syn::Error::into_compile_error)
}

/// Attribute arguments: an optional leading path literal, then `guard = path` entries.
struct Args {
    path: Option<LitStr>,
    guards: Vec<syn::Path>,
}

impl syn::parse::Parse for Args {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let mut path = None;
        let mut guards = Vec::new();
        if input.peek(LitStr) {
            path = Some(input.parse()?);
            if !input.is_empty() {
                input.parse::<syn::Token![,]>()?;
            }
        }
        while !input.is_empty() {
            let key: syn::Ident = input.parse()?;
            if key != "guard" {
                return Err(syn::Error::new(key.span(), "unknown argument, expected `guard = path`"));
            }
            input.parse::<syn::Token![=]>()?;
            guards.push(input.parse()?);
            if !input.is_empty() {
                input.parse::<syn::Token![,]>()?;
            }
        }
        Ok(Self { path, guards })
    }
}

impl Args {
    fn parse_for(args: TokenStream, what: &str, wants_path: bool) -> syn::Result<Self> {
        let parsed: Self = parse2(args.clone()).map_err(|e| {
            if wants_path {
                syn::Error::new(e.span(), format!("{what} expects a path: #[{what}(\"/path\")] ({e})"))
            } else {
                e
            }
        })?;
        match (&parsed.path, wants_path) {
            (None, true) => {
                Err(syn::Error::new(Span::call_site(), format!("{what} expects a path: #[{what}(\"/path\")]")))
            }
            (Some(path), false) => Err(syn::Error::new(path.span(), format!("#[{what}] takes no path"))),
            (Some(path), true) if !path.value().starts_with('/') => {
                Err(syn::Error::new(path.span(), "paths must start with `/`"))
            }
            _ => Ok(parsed),
        }
    }

    /// Statements running each guard in order; the first failure ends the request with its error.
    fn checks(&self) -> TokenStream {
        let guards = &self.guards;
        quote! { #( ::voltrs::__private::Output::into_result(#guards(&ctx).await)?; )* }
    }
}

fn no_args(args: &TokenStream, what: &str) -> syn::Result<()> {
    if args.is_empty() { Ok(()) } else { Err(syn::Error::new(args.span(), format!("{what} takes no arguments"))) }
}

fn no_input(sig: &Signature, what: &str) -> syn::Result<()> {
    match &sig.input {
        Some(ty) => Err(syn::Error::new(ty.span(), format!("{what} only receives `Ctx`"))),
        None => Ok(()),
    }
}

fn action(args: TokenStream, sig: Signature) -> syn::Result<TokenStream> {
    let checks = Args::parse_for(args, "action", false)?.checks();
    let item = &sig.item;
    let name = &item.sig.ident;
    let wrapper = format_ident!("__voltrs_action_{}", name);
    let name_str = name.to_string();
    let output = sig.output("an action")?;
    let (decode, input_ts) = match &sig.input {
        Some(ty) => (
            Some(quote!(let input: #ty = payload.decode()?;)),
            quote!(::core::option::Option::Some(<#ty as ::voltrs::__private::Type>::ts)),
        ),
        None => (None, quote!(::core::option::Option::None)),
    };
    let call = sig.call(sig.input.as_ref().map(|_| quote!(input)));
    let registration = register(quote! {
        ::voltrs::__private::ActionDef {
            name: #name_str,
            handler: #wrapper,
            input: #input_ts,
            output: <<#output as ::voltrs::__private::Output>::Ok as ::voltrs::__private::Type>::ts,
        }
    });
    Ok(quote! {
        #item

        #[doc(hidden)]
        #[allow(unused_variables)]
        fn #wrapper(
            ctx: ::voltrs::Ctx,
            payload: ::voltrs::__private::Payload,
        ) -> ::voltrs::__private::BoxFuture<::voltrs::Result<::voltrs::serde_json::Value>> {
            ::std::boxed::Box::pin(async move {
                #checks
                #decode
                ::voltrs::__private::encode(#call)
            })
        }

        #registration
    })
}

fn loader(args: TokenStream, sig: Signature) -> syn::Result<TokenStream> {
    let args = Args::parse_for(args, "loader", true)?;
    let checks = args.checks();
    let route = args.path.ok_or_else(|| syn::Error::new(Span::call_site(), "missing path"))?;
    no_input(&sig, "a loader")?;
    let item = &sig.item;
    let wrapper = format_ident!("__voltrs_loader_{}", item.sig.ident);
    let output = sig.output("a loader")?;
    let call = sig.call(None);
    let registration = register(quote! {
        ::voltrs::__private::LoaderDef {
            route: #route,
            handler: #wrapper,
            output: <<#output as ::voltrs::__private::Output>::Ok as ::voltrs::__private::Type>::ts,
        }
    });
    Ok(quote! {
        #item

        #[doc(hidden)]
        #[allow(unused_variables)]
        fn #wrapper(ctx: ::voltrs::Ctx) -> ::voltrs::__private::BoxFuture<::voltrs::Result<::voltrs::serde_json::Value>> {
            ::std::boxed::Box::pin(async move {
                #checks
                ::voltrs::__private::encode(#call)
            })
        }

        #registration
    })
}

fn sitemap(args: &TokenStream, sig: Signature) -> syn::Result<TokenStream> {
    no_args(args, "#[sitemap]")?;
    no_input(&sig, "a sitemap provider")?;
    let item = &sig.item;
    let wrapper = format_ident!("__voltrs_sitemap_{}", item.sig.ident);
    let call = sig.call(None);
    let registration = register(quote! {
        ::voltrs::__private::SitemapDef { handler: #wrapper }
    });
    Ok(quote! {
        #item

        #[doc(hidden)]
        #[allow(unused_variables)]
        fn #wrapper(
            ctx: ::voltrs::Ctx,
        ) -> ::voltrs::__private::BoxFuture<::voltrs::Result<::std::vec::Vec<::voltrs::SitemapEntry>>> {
            ::std::boxed::Box::pin(async move { ::voltrs::__private::Output::into_result(#call) })
        }

        #registration
    })
}

fn api(method: &str, args: TokenStream, sig: Signature) -> syn::Result<TokenStream> {
    let args = Args::parse_for(args, &method.to_lowercase(), true)?;
    let guards = &args.guards;
    let path = args.path.ok_or_else(|| syn::Error::new(Span::call_site(), "missing path"))?;
    no_input(&sig, "an API handler")?;
    let item = &sig.item;
    let wrapper = format_ident!("__voltrs_api_{}", item.sig.ident);
    let call = sig.call(None);
    let registration = register(quote! {
        ::voltrs::__private::ApiDef { method: #method, path: #path, handler: #wrapper }
    });
    Ok(quote! {
        #item

        #[doc(hidden)]
        #[allow(unused_variables)]
        fn #wrapper(ctx: ::voltrs::Ctx) -> ::voltrs::__private::BoxFuture<::voltrs::Response> {
            ::std::boxed::Box::pin(async move {
                #(
                    if let ::core::result::Result::Err(error) = ::voltrs::__private::Output::into_result(#guards(&ctx).await) {
                        return ::voltrs::__private::IntoResponse::into_response(error);
                    }
                )*
                ::voltrs::__private::IntoResponse::into_response(#call)
            })
        }

        #registration
    })
}

/// Registers a handler definition with `inventory`. Its `submit!` expands in the app crate with `cfg`s that newer
/// compilers do not know (`target_os = "qnx"`), which `-D warnings` would turn into errors there.
fn register(definition: TokenStream) -> TokenStream {
    quote! {
        #[allow(unexpected_cfgs)]
        const _: () = {
            ::voltrs::__private::inventory::submit! { #definition }
        };
    }
}
