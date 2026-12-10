//! Collects ReqIF documentation fences and configured project annotations from Rust.
//!
//! One exact `reqif-spec` or `reqif-relation` Rustdoc fence on an ordinary item or
//! impl method declares that item. Project attributes are collected as pending
//! candidates and selected only when their exact path is registered by a compact
//! annotation profile. Unregistered attributes, including argument errors, are
//! ignored at join.
//!
//! The collector parses source without compilation or macro expansion. It does not
//! resolve imports, modules, aliases, reexports, shadowing, `include!`, or `cfg`.
//! All parsed `cfg` branches participate. Fields, variants, parameters, expressions,
//! trait methods, foreign items, and opaque macro bodies are not annotation sites.
//!
//! Collected declarations and generated annotation records receive source
//! stable `AlternativeId`s in the form `reqif-rust:module::item`.

use std::borrow::Cow;

use reqif_core::{
    loader::ResourceLoader,
    source::LoadedSource,
    store::{Diagnostic, ResourceStore},
};
use syn::visit::Visit;

mod compact;
mod doc_source;

/// Loads ReqIF authoring data without compiling or executing Rust source.
///
/// ```reqif-spec
/// id = "REQ-RUST-SOURCE"
/// long_name = "Non-executing Rust extraction"
/// type = "TYPE-TOOL-REQUIREMENT"
/// values = { statement = "Rust requirement extraction shall collect documentation declarations and registered project annotations without executing code, expanding macros, resolving modules, or evaluating cfg conditions.", verification = "crates/reqif-rust/tests/attributes.rs::configured_project_annotations_generate_typed_evidence" }
/// ```
pub struct RustLoader;

impl ResourceLoader for RustLoader {
    fn load(&self, source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
        load(source)
    }
}

/// Collects authoring data while retaining spans in the original Rust source.
///
/// ```reqif-spec
/// id = "REQ-RUST-SPANS"
/// long_name = "Original Rust source locations"
/// type = "TYPE-TOOL-REQUIREMENT"
/// values = { statement = "Declarations, values, and diagnostics extracted from Rust shall retain byte locations in the original Rust resource, including UTF-8 text and CRLF line endings.", verification = "crates/reqif-rust/tests/attributes.rs::documentation_fences_lower_to_declarations_with_locators" }
/// ```
pub fn load(source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
    let file =
        syn::parse_str::<syn::File>(&mask_file_prefix(source.buffer())).map_err(|error| {
            let span = if error.span().source_text().is_none() {
                source.buffer().len()..source.buffer().len()
            } else {
                error.span().byte_range()
            };
            vec![Diagnostic::at(source.path(), Some(span), error.to_string())]
        })?;
    let mut collector = compact::Collector::new(&source);
    collector.visit_file(&file);
    if collector.errors.is_empty() {
        let mut resource = ResourceStore::new(source.clone());
        resource.append_authoring(collector.authoring);
        Ok(resource)
    } else {
        let mut errors: Vec<_> = collector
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
        Cow::Owned(format!("{}{}", " ".repeat(prefix), &text[prefix..]))
    }
}
