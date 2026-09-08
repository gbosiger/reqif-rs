//! Project-owned shorthand for generic, syntax-only trace annotations.

use proc_macro::TokenStream;
use quote::quote;
use syn::LitStr;

/// Marks implementation evidence without changing the annotated item.
///
/// ```compile_fail
/// #[reqif_coverage_demo_macros::implements(REQ)]
/// fn invalid() {}
/// ```
#[proc_macro_attribute]
pub fn implements(args: TokenStream, item: TokenStream) -> TokenStream {
    trace(args, item, "demo-implements")
}

/// Marks test evidence; does not add `#[test]` or execute the item.
///
/// ```compile_fail
/// #[reqif_coverage_demo_macros::tests("REQ", "OTHER")]
/// fn invalid() {}
/// ```
#[proc_macro_attribute]
pub fn tests(args: TokenStream, item: TokenStream) -> TokenStream {
    trace(args, item, "demo-tests")
}

fn trace(args: TokenStream, item: TokenStream, profile: &str) -> TokenStream {
    let id = syn::parse_macro_input!(args as LitStr);
    let item = proc_macro2::TokenStream::from(item);
    quote! {
        #[reqif_macros::trace(profile = #profile, target = #id)]
        #item
    }
    .into()
}
