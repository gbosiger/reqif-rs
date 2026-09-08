//! Collects generic `reqif_spec`, `reqif_relation`, and `trace` attributes on
//! existing Rust items unchanged, plus deprecated native and raw-TOML markers.
//! Core resolves generic spanned authoring against shared compact types at join.
//!
//! Generic attributes reserve bare names and exact `reqif_macros::` paths with
//! optional leading `::`. Ordinary item attributes and impl methods are collected,
//! not fields, variants, parameters, expressions, or trait methods. Other attributes
//! remain pending until batch profile registration is known; unregistered uses and
//! their argument errors are ignored. Imports, aliases, and shadowing are not resolved.
//! Project proc macros register exact paths/bare names through profile `macros`;
//! the collector does not expand them. Trace profiles create ordinary objects and
//! typed relations from generated evidence objects to declared target objects.
//!
//! Generic object/relation attributes and generated trace records receive source
//! `AlternativeId`s: `reqif-source:<percent-path>#Lline:Ccolumn`, one-based at the
//! original attribute start. Explicit alternative IDs win the single slot; these
//! external identifiers are not globally indexed. XML preserves locators. Paths
//! depend on the caller, with no repository-relative portability guarantee. Source
//! lines affect locators, not generated identity (profile/path/item/target).
//! Shared TOML does not automatically receive these code-created locators.
//!
//! `reqif!` / `Requirement` constants and library `implements` / `tests` are
//! deprecated compatibility, not required application scaffolding. Only direct
//! item-const initializers register module-qualified symbols. Generic declarations
//! use explicit string IDs, not application item symbols. Bare legacy annotation
//! names yield to project registrations. See the crate README for full boundaries,
//! compatibility symbol rules, profile syntax, and provenance guarantees.
//!
//! Legacy TOML fragments use `reqif_macros::requirements!`.
//! The legacy exact path `reqif_core::requirements!` is also supported.
//!
//! The input must parse as a Rust file. For legacy TOML, only the exact two-segment macro path
//! (optionally beginning with `::`) is selected. Its argument must be one raw
//! string literal, optionally followed by a comma. Parentheses, braces, and
//! brackets are accepted as macro delimiters. A leading UTF-8 BOM and shebang
//! are supported without changing source byte offsets.
//!
//! This is syntax collection, not compilation: no code is executed, macros are
//! not expanded, and modules and `include!` are not resolved. All parsed `cfg`
//! branches are collected, even when a compiler would disable them. Invocations
//! inside other macros' opaque token bodies are not visited.
//!
//! `#[reqif_macros::wrapper(field)] macro_rules! name { ... }` registers an
//! envelope `name! { field = RAW_STRING; /* zero or more Rust items */ }`.
//! Only unqualified wrapper invocations are recognized. Registrations are
//! file-wide (including disabled cfg branches), not Rust lexical resolution;
//! duplicate registered names are errors. Aliases, imports, shadowing, and
//! definitions inside opaque envelopes are not resolved. Definitions must be
//! visible in the parsed file, outside macro bodies. Templates are never read.
//! Trailing envelope items are visited recursively, including function bodies.
//! The wrapper author agrees to this static grammar; its expansion may forward
//! the literal to `reqif_macros::requirements!` or deliberately discard it.

use std::{borrow::Cow, collections::HashMap};

use reqif_core::{
    loader::ResourceLoader,
    source::LoadedSource,
    store::{Diagnostic, ResourceBuilder, ResourceStore},
};
use syn::{LitStr, Token, parse::ParseStream, visit::Visit};

mod compact;

/// Loads embedded authoring fragments without expanding or executing Rust.
#[reqif_macros::reqif_spec(
    id = "REQ-RUST-SOURCE",
    long_name = "Non-executing Rust extraction",
    type = "TYPE-TOOL-REQUIREMENT",
    values(
        statement = "Rust requirement extraction shall collect declarations and registered annotations without executing code, expanding macros, resolving modules, or evaluating cfg conditions.",
        verification = "crates/reqif-rust/tests/loader.rs::collects_all_parsed_cfg_branches_without_evaluating_them"
    )
)]
pub struct RustLoader;

impl ResourceLoader for RustLoader {
    fn load(&self, source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
        load(source)
    }
}

/// Collects native authoring and merges legacy TOML, retaining the original source.
///
/// Declaration, value, and diagnostic spans are byte ranges in that source.
/// References and document constraints are left for `Store::join`. Conflicting
/// languages within this file are rejected, with both declaration locations.
#[reqif_macros::reqif_spec(
    id = "REQ-RUST-SPANS",
    long_name = "Original Rust source locations",
    type = "TYPE-TOOL-REQUIREMENT",
    values(
        statement = "Declarations, values, and TOML diagnostics extracted from Rust shall retain byte locations in the original Rust resource, including UTF-8 text and CRLF line endings.",
        verification = "crates/reqif-rust/tests/loader.rs::translates_every_span_with_unicode_and_crlf_without_normalizing_source"
    )
)]
pub fn load(source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
    let file =
        syn::parse_str::<syn::File>(&mask_file_prefix(source.buffer())).map_err(|error| {
            // syn uses a synthetic call-site span for top-level end-of-input errors.
            let span = if error.span().source_text().is_none() {
                source.buffer().len()..source.buffer().len()
            } else {
                error.span().byte_range()
            };
            vec![Diagnostic::at(source.path(), Some(span), error.to_string())]
        })?;
    let mut registrations = Registrations::default();
    registrations.visit_file(&file);
    let mut compact = compact::Collector::new(&registrations.names, &source);
    compact.visit_file(&file);
    let mut macros = Requirements {
        wrappers: &registrations.names,
        literals: Vec::new(),
        errors: registrations
            .errors
            .into_iter()
            .chain(compact.errors)
            .collect(),
    };
    macros.visit_file(&file);
    let mut builder = ResourceBuilder::new(source.clone());
    let mut errors: Vec<_> = macros
        .errors
        .into_iter()
        .map(|error| {
            Diagnostic::at(
                source.path(),
                Some(error.span().byte_range()),
                error.to_string(),
            )
        })
        .collect();

    for literal in macros.literals {
        let span = literal.span().byte_range();
        let text = &source.buffer()[span.clone()];
        if !text.starts_with('r') || !literal.suffix().is_empty() {
            errors.push(Diagnostic::at(
                source.path(),
                Some(span),
                "requirements! expects one raw string literal without a suffix",
            ));
            continue;
        }
        // Slice the validated literal rather than using LitStr::value(), which
        // normalizes CRLF and would invalidate byte offsets after line breaks.
        let opening = text.find('"').expect("validated raw string has a quote");
        let offset = span.start + opening + 1;
        let fragment = &text[opening + 1..text.len() - opening];
        let extracted = LoadedSource::new(source.path().into(), fragment.into())
            .with_locator_path(source.locator_path().into());
        if let Err(diagnostics) = reqif_toml::emit_at(&extracted, offset, &mut builder) {
            errors.extend(diagnostics);
        }
    }
    if errors.is_empty() {
        let mut resource = builder.finish()?;
        resource.append_authoring(compact.authoring);
        Ok(resource)
    } else {
        errors.sort_by_key(|error| {
            error
                .location
                .as_ref()
                .and_then(|location| location.span.as_ref())
                .map(|span| span.start)
        });
        Err(errors)
    }
}

fn mask_file_prefix(text: &str) -> Cow<'_, str> {
    let mut prefix = if text.starts_with('\u{feff}') { 3 } else { 0 };
    let rest = &text[prefix..];
    if let Some(mut lookahead) = rest.strip_prefix("#!") {
        // Like syn::parse_file, distinguish a shebang from an inner attribute
        // after whitespace and non-doc comments, including nested block comments.
        'trivia: loop {
            lookahead = lookahead.trim_start_matches(|ch: char| {
                ch.is_whitespace() || matches!(ch, '\u{200e}' | '\u{200f}')
            });
            if lookahead.starts_with("//")
                && (!lookahead.starts_with("///") || lookahead.starts_with("////"))
                && !lookahead.starts_with("//!")
            {
                lookahead = lookahead.find('\n').map_or("", |i| &lookahead[i + 1..]);
                continue;
            }
            if let Some(after) = lookahead.strip_prefix("/**/") {
                lookahead = after;
                continue;
            }
            if lookahead.starts_with("/*")
                && (!lookahead.starts_with("/**") || lookahead.starts_with("/***"))
                && !lookahead.starts_with("/*!")
            {
                let bytes = lookahead.as_bytes();
                let mut depth = 1;
                let mut i = 2;
                while i + 1 < bytes.len() {
                    match &bytes[i..i + 2] {
                        b"/*" => {
                            depth += 1;
                            i += 2;
                        }
                        b"*/" => {
                            depth -= 1;
                            i += 2;
                            if depth == 0 {
                                lookahead = &lookahead[i..];
                                continue 'trivia;
                            }
                        }
                        _ => i += 1,
                    }
                }
            }
            break;
        }
        if !lookahead.starts_with('[') {
            prefix += rest.find('\n').unwrap_or(rest.len());
        }
    }
    if prefix == 0 {
        Cow::Borrowed(text)
    } else {
        // One space per byte, not per character, keeps Unicode prefix lengths
        // intact. Retain the shebang's newline and parse the remainder unmodified.
        Cow::Owned(format!("{}{}", " ".repeat(prefix), &text[prefix..]))
    }
}

fn qualified(path: &syn::Path, crate_name: &str, name: &str) -> bool {
    let segments = &path.segments;
    segments.len() == 2
        && segments[0].ident == crate_name
        && segments[1].ident == name
        && segments.iter().all(|segment| segment.arguments.is_none())
}

#[derive(Default)]
struct Registrations {
    names: HashMap<String, syn::Ident>,
    errors: Vec<syn::Error>,
}

impl<'ast> Visit<'ast> for Registrations {
    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        for attribute in &item.attrs {
            if !qualified(attribute.path(), "reqif_macros", "wrapper") {
                continue;
            }
            if !item.mac.path.is_ident("macro_rules") || item.ident.is_none() {
                self.errors.push(syn::Error::new_spanned(
                    attribute,
                    "wrapper must annotate a macro_rules! definition",
                ));
                continue;
            }
            match attribute.parse_args::<syn::Ident>() {
                Ok(field) => {
                    let name = item.ident.as_ref().unwrap();
                    if self.names.insert(name.to_string(), field).is_some() {
                        self.errors.push(syn::Error::new_spanned(
                            name,
                            "duplicate file-wide wrapper registration",
                        ));
                    }
                }
                Err(error) => self.errors.push(error),
            }
        }
    }

    fn visit_attribute(&mut self, attribute: &'ast syn::Attribute) {
        if qualified(attribute.path(), "reqif_macros", "wrapper") {
            self.errors.push(syn::Error::new_spanned(
                attribute,
                "wrapper must annotate a macro_rules! definition",
            ));
        }
    }
}

struct Requirements<'a> {
    wrappers: &'a HashMap<String, syn::Ident>,
    literals: Vec<LitStr>,
    errors: Vec<syn::Error>,
}

impl<'ast> Visit<'ast> for Requirements<'_> {
    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        if item.mac.path.is_ident("macro_rules") && item.ident.is_some() {
            return;
        }
        syn::visit::visit_item_macro(self, item);
    }

    fn visit_macro(&mut self, invocation: &'ast syn::Macro) {
        let direct = qualified(&invocation.path, "reqif_core", "requirements")
            || qualified(&invocation.path, "reqif_macros", "requirements");
        let field = invocation
            .path
            .get_ident()
            .and_then(|name| self.wrappers.get(&name.to_string()));
        if !direct && field.is_none() {
            return;
        }
        let parsed = invocation.parse_body_with(|input: ParseStream| {
            if let Some(expected) = field {
                let actual: syn::Ident = input.parse()?;
                if actual != *expected {
                    return Err(syn::Error::new_spanned(
                        actual,
                        format!("expected wrapper field `{expected}`"),
                    ));
                }
                input.parse::<Token![=]>()?;
            }
            let literal: LitStr = input.parse()?;
            let mut items = Vec::new();
            if field.is_some() {
                input.parse::<Token![;]>()?;
                while !input.is_empty() {
                    items.push(input.parse::<syn::Item>()?);
                }
            } else if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
            Ok((literal, items))
        });
        match parsed {
            Ok((literal, items)) => {
                self.literals.push(literal);
                for item in &items {
                    self.visit_item(item);
                }
            }
            Err(error) => {
                let span = if error.span().source_text().is_none() {
                    invocation.delimiter.span().close()
                } else {
                    error.span()
                };
                self.errors.push(syn::Error::new(span, error.to_string()));
            }
        }
    }
}
