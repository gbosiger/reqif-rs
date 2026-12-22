use std::path::Path;

use reqif_core::{
    model::kinds::{ReqIfAssociationKind as R, ReqIfAttributeKind as A, ReqIfNodeKind as K},
    source::LoadedSource,
    store::{Diagnostic, Store},
};

const TYPES: &str = r#"
[reqif]
spec-object-type = [{id = "REQUIREMENT"}, {id = "EVIDENCE"}]
spec-relation-type = [{id = "TRACE"}]
spec-object = [{id = "A", type = "REQUIREMENT"}, {id = "B", type = "REQUIREMENT"}]
"#;

const PROFILES: &str = r#"
[reqif.annotations.implementation]
macros = ["implements"]
type = "EVIDENCE"
relation_type = "TRACE"

[reqif.declarations.requirement]
macros = ["declare"]
type = "REQUIREMENT"
"#;

fn join(rust: &str, profiles: &str) -> Result<Store, Vec<Diagnostic>> {
    let rust = reqif_rust::load(LoadedSource::new("evidence.rs".into(), rust.into())).unwrap();
    let types = reqif_toml::load(LoadedSource::new(
        "types.toml".into(),
        format!("{TYPES}{profiles}"),
    ))
    .unwrap();
    Store::join(vec![rust, types])
}

fn assert_error_at(rust: &str, expected_message: &str, token: &str) {
    let Err(errors) = join(rust, PROFILES) else {
        panic!("expected an error for {rust:?}");
    };
    assert_eq!(errors.len(), 1);
    let error = &errors[0];
    assert!(error.message.contains(expected_message), "{error}");
    let location = error.location.as_ref().unwrap();
    let start = rust.find(token).unwrap();
    assert_eq!(location.path, Path::new("evidence.rs"));
    assert_eq!(location.span, Some(start..start + token.len()), "{error}");
}

#[test]
fn selected_profiles_report_the_parser_span_and_unselected_profiles_ignore_it() {
    for (rust, message, token) in [
        (
            r#"/* é */ #[implements("A", wrong())] struct Item;"#,
            "expected string literal",
            "wrong",
        ),
        (
            r#"#[implements("A"suffix)] struct Item;"#,
            "annotation target cannot have a suffix",
            r#""A"suffix"#,
        ),
        (
            "#[implements()] struct Item;",
            "annotation target list cannot be empty",
            ")",
        ),
        (
            r#"#[declare(id = "ITEM", long_name = wrong())] struct Item;"#,
            "declaration values must be unsuffixed",
            "wrong()",
        ),
    ] {
        assert_eq!(join(rust, "").unwrap().sources().len(), 1);
        assert_error_at(rust, message, token);
    }
}

#[test]
fn annotation_target_errors_report_the_offending_literal() {
    assert_error_at(
        r#"#[implements("A", "MISSING")] struct Item;"#,
        "annotation target \"MISSING\" must name a declared SpecObject",
        r#""MISSING""#,
    );
    assert_error_at(
        r##"#[implements("A", "B", r#"A"#)] struct Item;"##,
        "duplicate annotation target",
        r##"r#"A"#"##,
    );
}

#[test]
fn annotation_links_keep_each_target_span_and_stable_identity() {
    let rust = r#"#[implements("B", "A")] struct Item;"#;
    let store = join(rust, PROFILES).unwrap();
    let single = join(r#"#[implements("A")] struct Item;"#, PROFILES).unwrap();
    let (_, single_relation) = single.of_kind(K::SpecRelation).next().unwrap();
    let single_source = single
        .node(single_relation.reference(R::Source).unwrap())
        .unwrap()
        .string(A::Identifier)
        .unwrap();
    let source = store.find(single_source).unwrap();
    let relations: Vec<_> = store.of_kind(K::SpecRelation).collect();
    assert_eq!(relations.len(), 2);
    for ((_, relation), target_id) in relations.into_iter().zip(["A", "B"]) {
        assert_eq!(relation.reference(R::Type), store.find("TRACE"));
        assert_eq!(relation.reference(R::Source), Some(source));
        assert_eq!(relation.reference(R::Target), store.find(target_id));
        let target = relation
            .references()
            .iter()
            .find(|reference| reference.role == R::Target)
            .unwrap();
        let span = target.location.span.clone().unwrap();
        assert_eq!(target.location.path, Path::new("evidence.rs"));
        assert_eq!(&rust[span], format!("\"{target_id}\""));
        if target_id == "A" {
            assert_eq!(
                relation.string(A::Identifier),
                single_relation.string(A::Identifier)
            );
        }
    }
}
