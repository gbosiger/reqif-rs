//! Syntax-only markers for static ReqIF collection. No ReqIF model or TOML
//! validation is performed during compilation; use the resource loader and join.

use proc_macro::TokenStream;
use quote::ToTokens;
use syn::{LitStr, Token, parse::Parser};

/// Declares generic SpecObject syntax on an ordinary Rust item, unchanged.
/// Only literal syntax and a required string `id` are checked, not the model.
///
/// ```
/// #[reqif_macros::reqif_spec(id = "REQ-001", type = "SOT", values(text = "hello", n = 1))]
/// fn login() {}
/// ```
/// ```compile_fail
/// #[reqif_macros::reqif_spec(type = "SOT")]
/// fn invalid() {}
/// ```
/// ```compile_fail
/// #[reqif_macros::reqif_spec(id = "R", values(n = compute()))]
/// fn invalid() {}
/// ```
/// ```compile_fail
/// #[reqif_macros::reqif_spec(id = 1)]
/// fn invalid() {}
/// ```
#[proc_macro_attribute]
pub fn reqif_spec(args: TokenStream, item: TokenStream) -> TokenStream {
    declaration(args, item)
}

/// Declares generic SpecRelation syntax; returns the original item unchanged.
/// Only literal syntax and a required string `id` are checked. Type, endpoints,
/// attributes, and project configuration require later model validation.
///
/// ```
/// #[reqif_macros::reqif_relation(id = "REL", type = "SRT", source = "A", target = "B",
///     values = { text: "hello", scores: [1, 2] })]
/// fn relation_evidence() {}
/// ```
/// ```compile_fail
/// #[reqif_macros::reqif_relation(source = "A", target = "B")]
/// fn invalid() {}
/// ```
#[proc_macro_attribute]
pub fn reqif_relation(args: TokenStream, item: TokenStream) -> TokenStream {
    declaration(args, item)
}

fn declaration(args: TokenStream, item: TokenStream) -> TokenStream {
    match syn::parse::<reqif_syntax::AttributeFields>(args)
        .and_then(|fields| fields.id().map(|_| ()))
    {
        Ok(()) => item,
        Err(error) => error.into_compile_error().into(),
    }
}

/// Syntax-only request for project-configured object/relation generation.
/// Requires `profile = "name"` and `target = "ID"` (or a plain symbolic path).
/// Unknown/duplicate fields are errors. Returns the item unchanged; does not
/// resolve targets, validate configuration, generate records, or execute tests.
///
/// ```
/// #[reqif_macros::trace(profile = "demo-implements", target = "REQ")]
/// fn login() {}
/// ```
/// ```compile_fail
/// #[reqif_macros::trace(profile = "demo", target = "REQ", typo = true)]
/// fn invalid() {}
/// ```
/// ```compile_fail
/// #[reqif_macros::trace(profile = "demo")]
/// fn invalid() {}
/// ```
/// ```compile_fail
/// #[reqif_macros::trace(profile = "demo", target = requirement())]
/// fn invalid() {}
/// ```
#[proc_macro_attribute]
pub fn trace(args: TokenStream, item: TokenStream) -> TokenStream {
    match syn::parse::<reqif_syntax::TraceArgs>(args) {
        Ok(_) => item,
        Err(error) => error.into_compile_error().into(),
    }
}

/// Deprecated compatibility API: prefer [`reqif_spec`] on an ordinary item.
/// A literal-only requirement expression. At module scope use a named constant.
/// Schema and reference validation happen in the loader and `Store::join`.
///
/// ```
/// use reqif_macros::{reqif, implements, tests};
/// const MY_REQ: reqif_core::Requirement = reqif! {
///     id: "REQ-001", type: "SOT-REQ",
///     values: { text: "login", priority: 1, enabled: true, weight: 0.5 }
/// };
/// #[implements(MY_REQ)]
/// fn login() {}
/// #[tests("REQ-001")]
/// fn verify() { login(); }
/// assert_eq!(MY_REQ.id, "REQ-001");
/// ```
/// ```compile_fail
/// const R: reqif_core::Requirement = reqif_macros::reqif! { id: concat!("R", "1") };
/// ```
/// ```compile_fail
/// reqif_macros::reqif! { id: "R" }
/// ```
#[proc_macro]
pub fn reqif(input: TokenStream) -> TokenStream {
    let result = syn::parse::<reqif_syntax::Fields>(input).and_then(|fields| {
        let id = fields.id()?;
        Ok(quote::quote! { ::reqif_core::Requirement { id: #id } })
    });
    result.unwrap_or_else(syn::Error::into_compile_error).into()
}

/// Deprecated compatibility API: prefer [`trace`] with a project-owned profile.
/// Marks implementation evidence. Accepts one symbolic path or string identifier.
/// Returns the item unchanged; symbols are checked by core at join, not by Rust.
///
/// ```compile_fail
/// #[reqif_macros::implements(first, second)]
/// fn invalid() {}
/// ```
/// ```compile_fail
/// #[reqif_macros::implements(requirement())]
/// fn invalid() {}
/// ```
#[proc_macro_attribute]
pub fn implements(args: TokenStream, item: TokenStream) -> TokenStream {
    annotation(args, item)
}

/// Deprecated compatibility API: prefer [`trace`] with a project-owned profile.
/// Marks test evidence without adding `#[test]` or executing a test.
/// Returns the item unchanged; use `#[test]` separately for the Rust test harness.
///
/// ```compile_fail
/// #[reqif_macros::tests("REQ-001",)]
/// fn invalid() {}
/// ```
#[proc_macro_attribute]
pub fn tests(args: TokenStream, item: TokenStream) -> TokenStream {
    annotation(args, item)
}

fn annotation(args: TokenStream, item: TokenStream) -> TokenStream {
    match syn::parse::<reqif_syntax::Target>(args) {
        Ok(_) => item,
        Err(error) => error.into_compile_error().into(),
    }
}

/// Accepts exactly one unsuffixed raw string, with an optional trailing comma,
/// and expands to nothing. All Rust macro delimiters are accepted.
///
/// ```
/// reqif_macros::requirements!(r#"arbitrary TOML, validated only by the loader"#,);
/// ```
/// ```compile_fail
/// reqif_macros::requirements!("cooked");
/// ```
/// ```compile_fail
/// reqif_macros::requirements!(r"raw"suffix);
/// ```
/// ```compile_fail
/// reqif_macros::requirements!(r"one", r"two");
/// ```
#[proc_macro]
pub fn requirements(input: TokenStream) -> TokenStream {
    let parser = |input: syn::parse::ParseStream| {
        let literal: LitStr = input.parse()?;
        if !literal.to_token_stream().to_string().starts_with('r') || !literal.suffix().is_empty() {
            return Err(syn::Error::new_spanned(
                literal,
                "requirements! expects one raw string literal without a suffix",
            ));
        }
        if !input.is_empty() {
            input.parse::<Token![,]>()?;
        }
        Ok(())
    };
    match parser.parse(input) {
        Ok(()) => TokenStream::new(),
        Err(error) => error.into_compile_error().into(),
    }
}

/// Declares a static collector envelope on a `macro_rules!` definition, which
/// is returned unchanged. The argument is exactly one identifier, without a
/// trailing comma. It names the envelope field: `field = RAW_STRING; ITEMS...`.
/// ITEMS must be zero or more Rust items (including attributed functions/impls).
/// The macro author must implement that grammar and may forward or discard the
/// literal. This attribute does not inspect or rewrite the macro's rules.
///
/// The source collector recognizes only the exact `reqif_macros::wrapper` path
/// and unqualified invocations, using unique file-wide registrations, not Rust
/// lexical shadowing. It visits all parsed cfg branches without expansion, never
/// scans templates, and does not resolve aliases or registrations in macro bodies.
///
/// ```compile_fail
/// #[reqif_macros::wrapper(covers)]
/// fn not_a_macro() {}
/// ```
/// ```compile_fail
/// #[reqif_macros::wrapper(covers,)]
/// macro_rules! invalid { () => {} }
/// ```
#[proc_macro_attribute]
pub fn wrapper(args: TokenStream, item: TokenStream) -> TokenStream {
    let result = syn::parse::<syn::Ident>(args).and_then(|_| {
        let definition = syn::parse::<syn::ItemMacro>(item.clone())?;
        if definition.mac.path.is_ident("macro_rules") && definition.ident.is_some() {
            Ok(())
        } else {
            Err(syn::Error::new_spanned(
                definition,
                "wrapper must annotate a macro_rules! definition",
            ))
        }
    });
    match result {
        Ok(()) => item,
        Err(error) => error.into_compile_error().into(),
    }
}
