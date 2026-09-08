//! Project-owned syntax-only ReqIF annotations.

use proc_macro::TokenStream;
use quote::quote;
use reqif_syntax::AttributeFields;
use syn::{LitStr, Token, parse::Parser, punctuated::Punctuated};

/// Declares a project requirement without exposing its shared type in Rust.
#[proc_macro_attribute]
pub fn specifies(args: TokenStream, item: TokenStream) -> TokenStream {
    match syn::parse::<AttributeFields>(args).and_then(|fields| fields.id().map(|_| ())) {
        Ok(()) => item,
        Err(error) => error.into_compile_error().into(),
    }
}

/// Marks implementation evidence without changing the annotated item.
///
/// ```compile_fail
/// #[reqif_coverage_demo_macros::implements(REQ)]
/// fn invalid() {}
/// ```
#[proc_macro_attribute]
pub fn implements(args: TokenStream, item: TokenStream) -> TokenStream {
    targets(args).map_or_else(|error| error.into_compile_error().into(), |_| item)
}

/// Marks test evidence and registers the annotated function as a Rust test.
///
/// ```no_run
/// #[reqif_coverage_demo_macros::tests("REQ", "OTHER")]
/// fn invalid() {}
/// ```
#[proc_macro_attribute]
pub fn tests(args: TokenStream, item: TokenStream) -> TokenStream {
    if let Err(error) = targets(args) {
        return error.into_compile_error().into();
    }
    add_test(item)
}

fn targets(args: TokenStream) -> syn::Result<Punctuated<LitStr, Token![,]>> {
    let targets = Punctuated::<LitStr, Token![,]>::parse_terminated.parse(args)?;
    if targets.is_empty() {
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            "expected at least one target string literal",
        ));
    }
    if let Some(target) = targets.iter().find(|target| !target.suffix().is_empty()) {
        return Err(syn::Error::new(
            target.span(),
            "target cannot have a suffix",
        ));
    }
    Ok(targets)
}

fn add_test(item: TokenStream) -> TokenStream {
    let item = proc_macro2::TokenStream::from(item);
    if let Ok(mut function) = syn::parse2::<syn::ItemFn>(item.clone()) {
        if !function
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident("test"))
        {
            function.attrs.push(syn::parse_quote!(#[test]));
        }
        return quote!(#function).into();
    }
    if let Ok(mut function) = syn::parse2::<syn::ImplItemFn>(item) {
        if !function
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident("test"))
        {
            function.attrs.push(syn::parse_quote!(#[test]));
        }
        return quote!(#function).into();
    }
    syn::Error::new(
        proc_macro2::Span::call_site(),
        "tests must annotate a function",
    )
    .into_compile_error()
    .into()
}
