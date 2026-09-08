//! Syntax-only markers for static ReqIF collection. No ReqIF model or TOML
//! validation is performed during compilation; use the resource loader and join.

use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use reqif_syntax::{AttributeFields, Value, ValueKind};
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

/// Declares a SpecObject and appends a ReqIF details card to its Rustdoc.
/// This is the primary public spelling; [`reqif_spec`] remains compatible.
#[proc_macro_attribute]
pub fn spec(args: TokenStream, item: TokenStream) -> TokenStream {
    documented_declaration(args, item, "spec")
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

/// Declares a SpecRelation and appends a ReqIF details card to its Rustdoc.
/// This is the primary public spelling; [`reqif_relation`] remains compatible.
#[proc_macro_attribute]
pub fn relation(args: TokenStream, item: TokenStream) -> TokenStream {
    documented_declaration(args, item, "relation")
}

fn declaration(args: TokenStream, item: TokenStream) -> TokenStream {
    match syn::parse::<AttributeFields>(args).and_then(|fields| fields.id().map(|_| ())) {
        Ok(()) => item,
        Err(error) => error.into_compile_error().into(),
    }
}

fn documented_declaration(args: TokenStream, item: TokenStream, family: &str) -> TokenStream {
    let fields = match syn::parse::<AttributeFields>(args).and_then(|fields| {
        fields.id()?;
        Ok(fields)
    }) {
        Ok(fields) => fields,
        Err(error) => return error.into_compile_error().into(),
    };
    let doc = declaration_card(&fields, family);
    let doc_attr: syn::Attribute = syn::parse_quote!(#[doc = #doc]);

    if let Ok(mut item) = syn::parse::<syn::Item>(item.clone()) {
        append_item_doc(&mut item, doc_attr);
        return quote!(#item).into();
    }
    if let Ok(mut item) = syn::parse::<syn::ImplItemFn>(item) {
        item.attrs.push(doc_attr);
        return quote!(#item).into();
    }
    syn::Error::new(
        proc_macro::Span::call_site().into(),
        "ReqIF documentation attributes require a Rust item or impl method",
    )
    .into_compile_error()
    .into()
}

fn append_item_doc(item: &mut syn::Item, doc: syn::Attribute) {
    match item {
        syn::Item::Const(item) => item.attrs.push(doc),
        syn::Item::Enum(item) => item.attrs.push(doc),
        syn::Item::ExternCrate(item) => item.attrs.push(doc),
        syn::Item::Fn(item) => item.attrs.push(doc),
        syn::Item::ForeignMod(item) => item.attrs.push(doc),
        syn::Item::Impl(item) => item.attrs.push(doc),
        syn::Item::Macro(item) => item.attrs.push(doc),
        syn::Item::Mod(item) => item.attrs.push(doc),
        syn::Item::Static(item) => item.attrs.push(doc),
        syn::Item::Struct(item) => item.attrs.push(doc),
        syn::Item::Trait(item) => item.attrs.push(doc),
        syn::Item::TraitAlias(item) => item.attrs.push(doc),
        syn::Item::Type(item) => item.attrs.push(doc),
        syn::Item::Union(item) => item.attrs.push(doc),
        syn::Item::Use(item) => item.attrs.push(doc),
        syn::Item::Verbatim(_) => {}
        _ => {}
    }
}

fn declaration_card(fields: &AttributeFields, family: &str) -> String {
    let value = |key| {
        fields
            .0
            .iter()
            .find(|field| field.key == key)
            .map(|field| format_value(&field.value))
    };
    let id = value("id").expect("validated id");
    let label = if family == "spec" {
        "ReqIF specification"
    } else {
        "ReqIF relation"
    };
    let section = if family == "spec" {
        "Requirements"
    } else {
        "Relations"
    };
    let mut rows = Vec::new();
    for field in &fields.0 {
        if !matches!(field.key.as_str(), "id" | "alternative_id") {
            table_rows(&mut rows, &field.key, &field.value);
        }
    }
    format!(
        "<h3>{section}</h3><details><summary><strong>{label}</strong>: <code>{id}</code></summary><table><thead><tr><th>Field</th><th>Value</th></tr></thead><tbody>{}</tbody></table></details>",
        rows.join("")
    )
}

fn table_row(key: &str, value: String) -> String {
    format!(
        "<tr><th scope=\"row\"><code>{}</code></th><td>{value}</td></tr>",
        escape_html(key)
    )
}

fn table_rows(rows: &mut Vec<String>, key: &str, value: &Value) {
    if let ValueKind::Table(fields) = &value.kind {
        for field in fields {
            table_rows(rows, &format!("{key}.{}", field.key), &field.value);
        }
    } else {
        rows.push(table_row(key, value_cell(value)));
    }
}

fn value_cell(value: &Value) -> String {
    match &value.kind {
        ValueKind::String(_) => format_value(value),
        _ => format!("<code>{}</code>", format_value(value)),
    }
}

fn format_value(value: &Value) -> String {
    match &value.kind {
        ValueKind::String(value) => escape_html(&value.value()),
        ValueKind::Boolean(value) => value.to_string(),
        ValueKind::Integer(value) => value.to_string(),
        ValueKind::Float(value) => value.to_string(),
        ValueKind::Table(fields) => fields
            .iter()
            .map(|field| {
                format!(
                    "{} = {}",
                    escape_html(&field.key),
                    format_value(&field.value)
                )
            })
            .collect::<Vec<_>>()
            .join(", "),
        ValueKind::Array(values) => format!(
            "[{}]",
            values
                .iter()
                .map(format_value)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_cards_escape_html_and_show_family_details() {
        let spec: AttributeFields = syn::parse_str(
            r#"id = "A<&>\"'", type = "SOT", long_name = "A <name>", values(text = "A & B")"#,
        )
        .unwrap();
        assert_eq!(
            declaration_card(&spec, "spec"),
            "<h3>Requirements</h3><details><summary><strong>ReqIF specification</strong>: <code>A&lt;&amp;&gt;&quot;&#39;</code></summary><table><thead><tr><th>Field</th><th>Value</th></tr></thead><tbody><tr><th scope=\"row\"><code>type</code></th><td>SOT</td></tr><tr><th scope=\"row\"><code>long_name</code></th><td>A &lt;name&gt;</td></tr><tr><th scope=\"row\"><code>values.text</code></th><td>A &amp; B</td></tr></tbody></table></details>"
        );
        let relation: AttributeFields =
            syn::parse_str(r#"id = "R", type = "SRT", source = "A", target = "B""#).unwrap();
        assert!(declaration_card(&relation, "relation").contains(
            "<h3>Relations</h3><details><summary><strong>ReqIF relation</strong>: <code>R</code></summary><table><thead><tr><th>Field</th><th>Value</th></tr></thead><tbody><tr><th scope=\"row\"><code>type</code></th><td>SRT</td></tr><tr><th scope=\"row\"><code>source</code></th><td>A</td></tr><tr><th scope=\"row\"><code>target</code></th><td>B</td></tr>"
        ));
    }
}
