use std::{ops::Range, path::Path};

use reqif_core::{
    loader::ResourceLoader,
    model::kinds::{ReqIfAssociationRole as R, ReqIfAttributeKind as A, ReqIfNodeKind as N},
    source::LoadedSource,
    store::{Diagnostic, ResourceBuilder, ResourceStore, Store},
};
use reqif_rust::{RustLoader, load};

const DOCUMENT: &str = r#"[reqif]
lang = "en"
[reqif.header]
identifier = "DOC"
creation_time = "2026-07-31T12:00:00Z"
reqif_tool_id = "reqif-rust"
reqif_version = "1.2"
source_tool_id = "tests"
title = "Embedded document"

[[reqif.content.datatypes.string]]
identifier = "DT"
last_change = "2026-07-31T12:00:00Z"
max_length = 100

[[reqif.content.spec_types.spec_object_types]]
identifier = "TYPE"
last_change = "2026-07-31T12:00:00Z"
[[reqif.content.spec_types.spec_object_types.attributes]]
identifier = "ATTR"
last_change = "2026-07-31T12:00:00Z"
datatype = "DT"

[[reqif.content.spec_objects]]
identifier = "REQ"
last_change = "2026-07-31T12:00:00Z"
type = "TYPE"
[[reqif.content.spec_objects.values.string]]
definition = "ATTR"
value = "Hello"
"#;

fn source(text: &str) -> LoadedSource {
    LoadedSource::new("embedded.rs".into(), text.into())
}

// Embedded legacy markers emit syntax without standalone TOML source locators.
fn legacy_fragment(text: &str) -> ResourceStore {
    let source = source(text);
    let mut builder = ResourceBuilder::new(source.clone());
    reqif_toml::emit(&source, &mut builder).unwrap();
    builder.finish().unwrap()
}

fn errors(text: &str) -> Vec<Diagnostic> {
    match load(source(text)) {
        Ok(_) => panic!("unexpectedly accepted {text}"),
        Err(errors) => errors,
    }
}

fn spans(store: &Store) -> Vec<Range<usize>> {
    store
        .nodes()
        .flat_map(|(_, node)| {
            std::iter::once(node.location())
                .chain(node.attributes().iter().map(|a| &a.location))
                .chain(node.references().iter().map(|r| &r.location))
                .chain(node.payloads().iter().map(|p| &p.location))
                .filter_map(|location| location.span.clone())
        })
        .collect()
}

fn with_header(resource: ResourceStore) -> Store {
    let header = &DOCUMENT
        [DOCUMENT.find("[reqif.header]").unwrap()..DOCUMENT.find("[[reqif.content").unwrap()];
    Store::join(vec![resource, reqif_toml::load(source(header)).unwrap()]).unwrap()
}

fn assert_empty(resource: ResourceStore) {
    let store = with_header(resource);
    assert_eq!(store.nodes().count(), 3);
    assert!(store.node(store.root()).unwrap().attributes().is_empty());
    assert!(store.node(store.content()).unwrap().children().is_empty());
}

fn language_span(resource: ResourceStore) -> Range<usize> {
    let store = with_header(resource);
    store
        .node(store.root())
        .unwrap()
        .attributes()
        .iter()
        .find(|a| a.kind == A::Lang)
        .unwrap()
        .location
        .span
        .clone()
        .unwrap()
}

#[test]
fn translates_every_span_with_unicode_and_crlf_without_normalizing_source() {
    for newline in ["\n", "\r\n"] {
        for hashes in [0, 1, 3, 8] {
            let fragment = DOCUMENT
                .replace("Hello", "caf\u{e9} \u{1f600}")
                .replace('\n', newline);
            // With zero hashes, TOML's literal strings avoid embedded quotes.
            let fragment = if hashes == 0 {
                fragment.replace('"', "'")
            } else {
                fragment
            };
            let marks = "#".repeat(hashes);
            let prefix = format!(
                "// first line{newline}const TEXT: &str = \"\u{e9}\u{1f600}\"; reqif_core::requirements!(r{marks}\""
            );
            let text = format!("{prefix}{fragment}\"{marks},);");
            let expected = Store::join(vec![legacy_fragment(&fragment)]).unwrap();
            let standalone =
                Store::join(vec![reqif_toml::load(source(&fragment)).unwrap()]).unwrap();
            assert_eq!(standalone.of_kind(N::AlternativeId).count(), 4);
            assert_eq!(standalone.nodes().count(), expected.nodes().count() + 4);
            let store = load(source(&text)).unwrap();
            assert_eq!(store.source.path(), Path::new("embedded.rs"));
            assert_eq!(store.source.buffer(), text);
            let store = Store::join(vec![store]).unwrap();
            assert_eq!(store.of_kind(N::AlternativeId).count(), 0);
            assert_eq!(store.nodes().count(), expected.nodes().count());
            assert_eq!(
                spans(&store),
                spans(&expected)
                    .into_iter()
                    .map(|span| span.start + prefix.len()..span.end + prefix.len())
                    .collect::<Vec<_>>()
            );
            for ((id, actual), (expected_id, expected)) in store.nodes().zip(expected.nodes()) {
                assert_eq!(id, expected_id);
                assert_eq!(actual.kind(), expected.kind());
                assert_eq!(actual.parent(), expected.parent());
                assert_eq!(
                    actual
                        .attributes()
                        .iter()
                        .map(|a| (a.kind, &a.value))
                        .collect::<Vec<_>>(),
                    expected
                        .attributes()
                        .iter()
                        .map(|a| (a.kind, &a.value))
                        .collect::<Vec<_>>()
                );
                assert_eq!(
                    actual
                        .children()
                        .iter()
                        .map(|c| (c.role, c.node))
                        .collect::<Vec<_>>(),
                    expected
                        .children()
                        .iter()
                        .map(|c| (c.role, c.node))
                        .collect::<Vec<_>>()
                );
                assert_eq!(
                    actual
                        .references()
                        .iter()
                        .map(|r| (r.role, &r.identifier, r.resolved))
                        .collect::<Vec<_>>(),
                    expected
                        .references()
                        .iter()
                        .map(|r| (r.role, &r.identifier, r.resolved))
                        .collect::<Vec<_>>()
                );
            }
            let object = store.node(store.find("REQ").unwrap()).unwrap();
            assert_eq!(object.reference(R::Type), store.find("TYPE"));
            assert_eq!(
                store
                    .node(object.children()[0].node)
                    .unwrap()
                    .string(A::TheValue),
                Some("caf\u{e9} \u{1f600}")
            );
        }
    }
}

#[test]
fn merges_all_nodes_in_nested_items_and_retains_first_identical_language() {
    let text = format!(
        "reqif_core::requirements!(r#\"{DOCUMENT}\"#);\n\
         mod nested {{ fn f() {{ ::reqif_core::requirements! {{ r###\"{DOCUMENT}\"###, }} }} }}"
    );
    let store = load(source(&text)).unwrap();
    let diagnostics = Store::join(vec![store]).err().unwrap();
    for identifier in ["DOC", "DT", "TYPE", "ATTR", "REQ"] {
        let diagnostic = diagnostics
            .iter()
            .find(|d| {
                d.message
                    .contains(&format!("duplicate identifier {identifier:?}"))
            })
            .unwrap();
        let literal = format!("\"{identifier}\"");
        let first = text.find(&literal).unwrap();
        // Identifier declarations precede references to the same identifier.
        let declaration = DOCUMENT.find(&literal).unwrap();
        let second = text.rfind(DOCUMENT).unwrap() + declaration;
        assert_eq!(
            diagnostic.location.as_ref().unwrap().span,
            Some(second..second + literal.len())
        );
        assert_eq!(
            diagnostic.related[0].span,
            Some(first..first + literal.len())
        );
    }
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("additional header"))
    );

    // Distinct declarations permit arena queries while retaining both sessions.
    let second = DOCUMENT[DOCUMENT.find("[[reqif.content").unwrap()..]
        .replace("\"DT\"", "\"DT2\"")
        .replace("\"TYPE\"", "\"TYPE2\"")
        .replace("\"ATTR\"", "\"ATTR2\"")
        .replace("\"REQ\"", "\"REQ2\"");
    let second = format!("[reqif]\nlang = \"en\"\n{second}");
    let text = format!(
        "reqif_core::requirements!(r#\"{DOCUMENT}\"#);\nmod nested {{ fn f() {{ ::reqif_core::requirements! {{ r###\"{second}\"###, }} }} }}"
    );
    let store = Store::join(vec![load(source(&text)).unwrap()]).unwrap();
    for kind in [
        N::DatatypeDefinitionString,
        N::SpecObjectType,
        N::AttributeDefinitionString,
        N::SpecObject,
        N::AttributeValueString,
    ] {
        assert_eq!(store.of_kind(kind).count(), 2);
    }
    let first_offset = text.find(DOCUMENT).unwrap();
    let second_offset = text.find(&second).unwrap();
    let lang = &store.node(store.root()).unwrap().attributes()[0];
    assert_eq!(
        lang.location.span.as_ref().unwrap().start,
        first_offset + DOCUMENT.find("\"en\"").unwrap()
    );
    let expected = with_header(legacy_fragment(&second));
    assert_eq!(store.nodes().count(), 13);
    assert_eq!(store.of_kind(N::AlternativeId).count(), 0);
    for ((_, actual), (_, expected)) in store
        .nodes()
        .filter(|(_, n)| {
            n.location()
                .span
                .as_ref()
                .is_some_and(|s| s.start >= second_offset)
        })
        .zip(
            expected
                .nodes()
                .filter(|(_, n)| !matches!(n.kind(), N::Root | N::Content | N::Header)),
        )
    {
        assert_eq!(actual.kind(), expected.kind());
        let span = expected.location().span.as_ref().unwrap();
        assert_eq!(
            actual.location().span,
            Some(span.start + second_offset..span.end + second_offset)
        );
    }
}

#[test]
fn conflicting_languages_report_both_original_locations() {
    let text = "reqif_core::requirements!(r#\"[reqif]\nlang = \"en\"\"#);\n\
                reqif_core::requirements!{r##\"[reqif]\nlang = \"de\"\"##}";
    let diagnostics = errors(text);
    assert_eq!(diagnostics.len(), 1);
    let diagnostic = &diagnostics[0];
    assert!(
        diagnostic
            .message
            .contains("conflicting document languages")
    );
    let location = diagnostic.location.as_ref().unwrap();
    assert_eq!(location.path, Path::new("embedded.rs"));
    assert_eq!(&text[location.span.clone().unwrap()], "\"de\"");
    assert_eq!(diagnostic.related.len(), 1);
    assert_eq!(diagnostic.related[0].path, Path::new("embedded.rs"));
    assert_eq!(&text[diagnostic.related[0].span.clone().unwrap()], "\"en\"");
}

#[test]
fn ignores_unrelated_paths_comments_strings_and_opaque_macro_bodies() {
    let text = r###"
// reqif_core::requirements!("invalid");
/* reqif_core::requirements!("invalid"); */
/// reqif_core::requirements!("invalid");
fn f() {}
const TEXT: &str = "reqif_core::requirements!(not_raw)";
requirements!(invalid);
other::requirements!(invalid);
reqif_core::other!(invalid);
outer::reqif_core::requirements!(invalid);
reqif_core::requirements::other!(invalid);
wrapper! { reqif_core::requirements!(invalid); }
macro_rules! hidden { () => { reqif_core::requirements!(invalid); } }
include!("file-that-does-not-exist.rs");
mod unloaded;
"###;
    let store = load(source(text)).unwrap();
    assert_eq!(store.source.buffer(), text);
    assert_empty(store);
}

#[test]
fn collects_all_parsed_cfg_branches_without_evaluating_them() {
    let text = r##"
#[cfg(any())]
mod disabled {
    reqif_core::requirements! { r#"[reqif]
lang = "en""# }
}
#[cfg(not(any()))]
reqif_core::requirements![r#"[reqif]
lang = "de""#,];
"##;
    assert!(
        errors(text)[0]
            .message
            .contains("conflicting document languages")
    );
}

#[test]
fn loader_trait_and_empty_valid_files() {
    let loader: &dyn ResourceLoader = &RustLoader;
    for text in [
        "",
        "// only a comment",
        "fn f() {}",
        "reqif_core::requirements!(r\"[reqif]\");",
    ] {
        let store = loader.load(source(text)).unwrap();
        assert_eq!(store.source.buffer(), text);
        assert_empty(store);
    }
}

#[test]
fn visits_impl_items_and_expression_macros_without_expansion() {
    let text = r##"
struct Example;
impl Example {
    reqif_core::requirements! { r#"[reqif]
lang = "en""# }
    fn method() {
        let _value = reqif_core::requirements!(r#"[reqif]
lang = "de""#);
    }
}
"##;
    assert!(
        errors(text)[0]
            .message
            .contains("conflicting document languages")
    );
}

#[test]
fn preserves_offsets_after_a_utf8_byte_order_mark() {
    let text = "\u{feff}reqif_core::requirements!(r#\"[reqif]\nlang = \"en\"\"#);";
    let store = load(source(text)).unwrap();
    let start = text.find("\"en\"").unwrap();
    assert_eq!(language_span(store), start..start + 4);
}

#[test]
fn shebang_and_bom_preserve_all_macro_spans_and_original_source() {
    for bom in ["", "\u{feff}"] {
        for newline in ["\n", "\r\n"] {
            let prefix = format!(
                "{bom}#!/usr/bin/env rust-script caf\u{e9} \u{1f600}{newline}\
                 reqif_core::requirements!(r###\""
            );
            let text = format!("{prefix}{DOCUMENT}\"###);");
            assert!(syn::parse_file(&text).is_ok());
            let store = load(source(&text)).unwrap();
            let expected = Store::join(vec![legacy_fragment(DOCUMENT)]).unwrap();
            assert_eq!(store.source.path(), Path::new("embedded.rs"));
            assert_eq!(store.source.buffer(), text);
            let store = Store::join(vec![store]).unwrap();
            assert_eq!(
                spans(&store),
                spans(&expected)
                    .into_iter()
                    .map(|span| span.start + prefix.len()..span.end + prefix.len())
                    .collect::<Vec<_>>()
            );
        }
    }
    for text in [
        "\u{feff}",
        "#!/usr/bin/env rust-script \u{e9}\u{1f600}",
        "\u{feff}#!/usr/bin/env rust-script \u{e9}\u{1f600}\r\n",
        "#! reqif_core::requirements!(invalid);",
    ] {
        let store = load(source(text)).unwrap();
        assert_eq!(store.source.buffer(), text);
        assert_empty(store);
    }
}

#[test]
fn shebang_detection_preserves_inner_attributes_after_whitespace_and_comments() {
    for trivia in [
        "",
        " \t\r\n",
        "\u{200e}\u{200f}",
        "/* outer /* nested */ \u{e9}\u{1f600} */",
        "/**/",
        "/***/",
        "// \u{e9}\u{1f600}\n",
        "//// not a doc comment\n",
        " /* first */ // second\n /* third */ ",
    ] {
        let text = format!(
            "\u{feff}#!{trivia}[allow(dead_code)]\n\
             reqif_core::requirements!(r#\"[reqif]\nlang = \"en\"\"#);"
        );
        assert!(syn::parse_file(&text).is_ok(), "{trivia:?}");
        let store = load(source(&text)).unwrap();
        let start = text.find("\"en\"").unwrap();
        assert_eq!(language_span(store), start..start + 4);

        let invalid = text.replace("allow(dead_code)", "=");
        assert!(syn::parse_file(&invalid).is_err());
        let diagnostics = errors(&invalid);
        let span = diagnostics[0]
            .location
            .as_ref()
            .unwrap()
            .span
            .clone()
            .unwrap();
        assert_eq!(&invalid[span], "=");
    }
    // Doc comments are tokens, not trivia used to disambiguate an attribute.
    for comment in [
        "/// doc",
        "//! doc",
        "/** doc */",
        "/*! doc */",
        "/* unclosed",
    ] {
        let text = format!("#!{comment}\nreqif_core::requirements!(r\"[reqif]\");");
        assert!(syn::parse_file(&text).is_ok());
        assert!(load(source(&text)).is_ok());
    }
}

#[test]
fn errors_after_shebang_and_bom_have_absolute_valid_byte_spans() {
    for prefix in [
        "\u{feff}",
        "#!/usr/bin/env rust-script \u{e9}\u{1f600}\n",
        "\u{feff}#!/usr/bin/env rust-script \u{e9}\u{1f600}\r\n",
    ] {
        for (body, offending) in [
            ("fn f() { let = 1; }", "="),
            ("`", "`"),
            ("fn unfinished", ""),
            ("reqif_core::requirements!(r\"[reqif]\nlang = @\");", "@"),
            ("reqif_core::requirements!(\"[reqif]\");", "\"[reqif]\""),
        ] {
            let text = format!("{prefix}{body}");
            let diagnostics = errors(&text);
            assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
            let location = diagnostics[0].location.as_ref().unwrap();
            let span = location.span.as_ref().unwrap();
            assert_eq!(location.path, Path::new("embedded.rs"));
            assert_eq!(
                span.start,
                text.rfind(offending).unwrap(),
                "{diagnostics:?}"
            );
            assert!(text.get(span.clone()).is_some(), "{diagnostics:?}");
            if offending.is_empty() {
                assert_eq!(span.end, text.len());
            }
        }
    }
}

#[test]
fn empty_macro_argument_errors_point_to_the_invocation_closing_delimiter() {
    for (open, close) in [("(", ")"), ("{", "}"), ("[", "]")] {
        for body in ["", " /* \u{e9}\u{1f600} */ ", "// \u{e9}\u{1f600}\n"] {
            let semicolon = if open == "{" { "" } else { ";" };
            let text = format!(
                "\u{feff}#!/usr/bin/env rust-script \u{e9}\u{1f600}\n\
                 const TEXT: &str = \"\u{e9}\u{1f600}\";\n\
                 reqif_core::requirements!{open}{body}{close}{semicolon}"
            );
            let diagnostics = errors(&text);
            assert_eq!(diagnostics.len(), 1);
            let location = diagnostics[0].location.as_ref().unwrap();
            assert_eq!(location.path, Path::new("embedded.rs"));
            let start = text.rfind(close).unwrap();
            assert_eq!(location.span, Some(start..start + 1), "{diagnostics:?}");
        }
    }
}

#[test]
fn rejects_non_raw_or_malformed_arguments_at_original_byte_positions() {
    for (body, offending) in [
        ("\"[reqif]\\n\"", "\"[reqif]\\n\""),
        ("br\"[reqif]\"", "br\"[reqif]\""),
        ("123", "123"),
        ("concat!(r\"[reqif]\")", "concat"),
        ("r\"[reqif]\"suffix", "r\"[reqif]\"suffix"),
        ("r\"[reqif]\" r\"extra\"", "r\"extra\""),
        ("r\"[reqif]\", r\"extra\"", "r\"extra\""),
        ("r\"[reqif]\",,", ","),
    ] {
        let prefix = "const TEXT: &str = \"\u{e9}\u{1f600}\"; reqif_core::requirements!(";
        let text = format!("{prefix}{body});");
        let diagnostics = errors(&text);
        assert_eq!(diagnostics.len(), 1, "{body}: {diagnostics:?}");
        let location = diagnostics[0].location.as_ref().unwrap();
        assert_eq!(location.path, Path::new("embedded.rs"));
        let start = prefix.len() + body.rfind(offending).unwrap();
        assert_eq!(
            location.span,
            Some(start..start + offending.len()),
            "{body}"
        );
    }
    let text = "reqif_core::requirements!();";
    let diagnostics = errors(text);
    let span = diagnostics[0]
        .location
        .as_ref()
        .unwrap()
        .span
        .clone()
        .unwrap();
    assert!(text.get(span).is_some());
}

#[test]
fn invalid_rust_and_lexical_errors_use_utf8_byte_offsets() {
    for (text, offending) in [
        (
            "const TEXT: &str = \"\u{e9}\u{1f600}\"; fn f() { let = 1; }",
            "=",
        ),
        ("// \u{e9}\u{1f600}\r\nfn f() { let = 1; }", "="),
        ("const TEXT: &str = \"\u{e9}\u{1f600}\"; `", "`"),
    ] {
        let diagnostics = errors(text);
        let location = diagnostics[0].location.as_ref().unwrap();
        let start = text.rfind(offending).unwrap();
        assert_eq!(location.path, Path::new("embedded.rs"));
        let span = location.span.as_ref().unwrap();
        assert_eq!(span.start, start, "{diagnostics:?}");
        assert!(text.get(span.clone()).is_some());
    }
    assert!(!errors("reqif_core::requirements!(r\"[reqif]\"); fn broken(").is_empty());
}

#[test]
fn rust_end_of_input_errors_point_to_eof_not_a_synthetic_call_site() {
    let text = "const TEXT: &str = \"\u{e9}\u{1f600}\"; fn unfinished";
    let diagnostics = errors(text);
    assert_eq!(
        diagnostics[0].location.as_ref().unwrap().span,
        Some(text.len()..text.len())
    );
}

#[test]
fn translates_toml_syntax_and_shape_errors_instead_of_virtual_locations() {
    for fragment in [
        "[reqif]\nlang = @",
        "[reqif]\r\n# \u{e9}\u{1f600}\r\nlang = @",
        "[reqif]\nlang = 123",
        "[reqif]\nunknown = true",
        "[reqif.header]\nidentifier = 'DOC'",
        "",
    ] {
        let expected = match reqif_toml::load(source(fragment)) {
            Ok(_) => panic!("unexpectedly valid TOML fragment"),
            Err(errors) => errors,
        };
        let prefix = "const TEXT: &str = \"\u{e9}\u{1f600}\";\nreqif_core::requirements!(r###\"";
        let text = format!("{prefix}{fragment}\"###);");
        let actual = errors(&text);
        assert_eq!(actual.len(), expected.len());
        for (actual, expected) in actual.iter().zip(expected) {
            assert_eq!(actual.message, expected.message);
            let location = actual.location.as_ref().unwrap();
            assert_eq!(location.path, Path::new("embedded.rs"));
            assert_eq!(
                location.span,
                expected
                    .location
                    .unwrap()
                    .span
                    .map(|span| span.start + prefix.len()..span.end + prefix.len())
            );
            if let Some(span) = &location.span {
                assert!(text.get(span.clone()).is_some());
            }
        }
    }
}

#[test]
fn collects_errors_from_every_selected_macro() {
    let text = "reqif_core::requirements!(123);\n\
                reqif_core::requirements!(r\"[reqif]\nlang = @\");\n\
                reqif_core::requirements!(false);";
    let diagnostics = errors(text);
    assert_eq!(diagnostics.len(), 3);
    let offsets = diagnostics
        .iter()
        .map(|error| {
            error
                .location
                .as_ref()
                .unwrap()
                .span
                .as_ref()
                .unwrap()
                .start
        })
        .collect::<Vec<_>>();
    assert!(offsets.windows(2).all(|pair| pair[0] < pair[1]));
}

const WRAPPER: &str = r#"
#[reqif_macros::wrapper(covers)]
macro_rules! covered_test {
    (covers = $literal:literal; $($item:item)*) => {
        reqif_macros::requirements!($literal);
        reqif_macros::requirements!("template must never be collected");
        $($item)*
    };
}
"#;

#[test]
fn wrappers_merge_header_objects_and_nested_direct_markers() {
    let split = DOCUMENT.find("[[reqif.content.spec_objects]]").unwrap();
    let (schema, object) = DOCUMENT.split_at(split);
    let second = object.replace("\"REQ\"", "\"REQ2\"");
    let text = format!(
        "{WRAPPER}
         ::reqif_macros::requirements!(r###\"{schema}\"###,);
         covered_test! {{ covers = r###\"{object}\"###;
             #[test] fn example() {{
                 reqif_macros::requirements!(r###\"{second}\"###);
             }}
         }}"
    );
    let store = Store::join(vec![load(source(&text)).unwrap()]).unwrap();
    assert_eq!(store.of_kind(N::Header).count(), 1);
    assert_eq!(store.of_kind(N::SpecObject).count(), 2);
    for id in ["REQ", "REQ2"] {
        let node = store.node(store.find(id).unwrap()).unwrap();
        assert_eq!(node.reference(R::Type), store.find("TYPE"));
        let attr = node
            .attributes()
            .iter()
            .find(|a| a.kind == A::Identifier)
            .unwrap();
        assert_eq!(
            &text[attr.location.span.clone().unwrap()],
            format!("\"{id}\"")
        );
    }
}

#[test]
fn wrapper_spans_preserve_bom_shebang_unicode_and_crlf() {
    for newline in ["\n", "\r\n"] {
        let fragment = DOCUMENT
            .replace("Hello", "caf\u{e9} \u{1f600}")
            .replace('\n', newline);
        let prefix = format!(
            "\u{feff}#!/usr/bin/env rust-script \u{e9}\u{1f600}{newline}{WRAPPER}{newline}covered_test! {{ covers = r###\""
        );
        let text = format!("{prefix}{fragment}\"###; }}");
        let resource = load(source(&text)).unwrap();
        assert_eq!(resource.source.buffer(), text);
        let store = Store::join(vec![resource]).unwrap();
        let expected = Store::join(vec![legacy_fragment(&fragment)]).unwrap();
        assert_eq!(
            spans(&store),
            spans(&expected)
                .into_iter()
                .map(|span| span.start + prefix.len()..span.end + prefix.len())
                .collect::<Vec<_>>()
        );

        let invalid = text.replace("max_length = 100", "max_length = @");
        let diagnostics = errors(&invalid);
        let span = diagnostics[0]
            .location
            .as_ref()
            .unwrap()
            .span
            .clone()
            .unwrap();
        assert_eq!(&invalid[span], "@");
    }
}

#[test]
fn wrapper_envelopes_require_exact_field_raw_literal_and_rust_items() {
    for (body, message) in [
        ("other = r\"[reqif]\";", "expected wrapper field `covers`"),
        ("covers = \"[reqif]\";", "raw string literal"),
        ("covers = r\"[reqif]\"suffix;", "without a suffix"),
        ("covers = br\"[reqif]\";", "string literal"),
        ("covers = concat!(r\"[reqif]\");", "string literal"),
        ("covers = r\"[reqif]\",;", "`;`"),
        ("covers = r\"[reqif]\"; let value = 1;", "expected"),
        ("covers = r\"[reqif]\"; 42", "expected"),
        ("covers = r\"[reqif]\"; fn broken", "expected"),
        ("", "expected"),
    ] {
        let text = format!("{WRAPPER}\ncovered_test! {{ {body} }}");
        let diagnostics = errors(&text);
        assert_eq!(diagnostics.len(), 1, "{body}: {diagnostics:?}");
        assert!(
            diagnostics[0].message.contains(message),
            "{body}: {diagnostics:?}"
        );
        let span = diagnostics[0]
            .location
            .as_ref()
            .unwrap()
            .span
            .clone()
            .unwrap();
        assert!(span.start >= WRAPPER.len());
        assert!(text.get(span).is_some());
    }
}

#[test]
fn wrapper_annotations_reject_bad_arguments_targets_and_duplicate_names() {
    for definition in [
        "#[reqif_macros::wrapper()] macro_rules! bad { () => {} }",
        "#[reqif_macros::wrapper(covers,)] macro_rules! bad { () => {} }",
        "#[reqif_macros::wrapper(covers, requirements)] macro_rules! bad { () => {} }",
        "#[reqif_macros::wrapper(\"covers\")] macro_rules! bad { () => {} }",
        "#[reqif_macros::wrapper(covers)] fn bad() {}",
        "#[reqif_macros::wrapper(covers)] other! {}",
    ] {
        assert!(!errors(definition).is_empty(), "{definition}");
    }
    let text = format!("{WRAPPER} mod nested {{ {WRAPPER} }}");
    assert!(errors(&text)[0].message.contains("duplicate file-wide"));
}

#[test]
fn wrappers_are_file_wide_cfg_blind_and_only_unqualified() {
    let text = format!(
        "covered_test! {{ covers = r#\"[reqif]\nlang = \"en\"\"#; }}
        #[cfg(any())] mod declarations {{ {WRAPPER} }}"
    );
    let start = text.find("\"en\"").unwrap();
    assert_eq!(
        language_span(load(source(&text)).unwrap()),
        start..start + 4
    );
    let conflict = format!(
        "{text}
        #[cfg(any())] covered_test! {{ covers = r#\"[reqif]\nlang = \"de\"\"#; }}"
    );
    assert!(
        errors(&conflict)[0]
            .message
            .contains("conflicting document languages")
    );

    let text = format!(
        "{WRAPPER}
        crate::covered_test!(invalid);
        ::covered_test!(invalid);
        unknown! {{ covered_test!(invalid); }}
        requirements!(invalid);
        alias::requirements!(invalid);
        outer::reqif_macros::requirements!(invalid);"
    );
    assert_empty(load(source(&text)).unwrap());
}

#[test]
fn wrappers_visit_nested_envelopes_and_impl_items_but_not_templates() {
    let text = format!(
        r##"{WRAPPER}
        #[::reqif_macros::wrapper(requirements)]
        macro_rules! documented_impl {{ ($($tokens:tt)*) => {{}} }}
        covered_test! {{ covers = r"[reqif]";
            documented_impl! {{ requirements = r"[reqif]";
                impl Example {{
                    fn method() {{ reqif_macros::requirements!(r#"[reqif]
lang = "en""#); }}
                }}
            }}
            macro_rules! hidden {{ () => {{ reqif_macros::requirements!(invalid); }} }}
        }}"##
    );
    let start = text.find("\"en\"").unwrap();
    assert_eq!(
        language_span(load(source(&text)).unwrap()),
        start..start + 4
    );
}
