use reqif_core::{
    loader::{LoadRequest, load_resources},
    model::kinds::{ReqIfAssociationKind as R, ReqIfAttributeKind as A, ReqIfNodeKind as N},
    source::LoadedSource,
    store::{Diagnostic, Node, Store},
};
use reqif_rust::RustLoader;
use reqif_toml::TomlLoader;
use std::{collections::BTreeMap, num::NonZeroUsize, path::PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn values<'a>(store: &'a Store, object: &'a Node) -> impl Iterator<Item = (&'a str, &'a str)> {
    object
        .children()
        .iter()
        .filter(|child| child.role == R::Values)
        .map(|child| {
            let value = store.node(child.node).unwrap();
            let definition = store.node(value.reference(R::Definition).unwrap()).unwrap();
            (
                definition.string(A::Identifier).unwrap(),
                value.string(A::TheValue).unwrap(),
            )
        })
}

// Project policy is independent of core ReqIF validity and storage layout.
fn project_checks(store: &Store) -> Vec<Diagnostic> {
    let mut errors = Vec::new();
    for (_, object) in store.of_kind(N::SpecObject) {
        for required in ["ATTR-STATEMENT", "ATTR-VERIFICATION"] {
            if !values(store, object)
                .any(|(definition, text)| definition == required && !text.trim().is_empty())
            {
                errors.push(Diagnostic::at(
                    &object.location().path,
                    object.location().span.clone(),
                    format!(
                        "{} must supply nonempty {required}",
                        object.string(A::Identifier).unwrap()
                    ),
                ));
            }
        }
    }
    errors
}

fn snapshot(store: &Store) -> BTreeMap<String, Vec<(String, String)>> {
    store
        .of_kind(N::SpecObject)
        .map(|(_, object)| {
            (
                object.string(A::Identifier).unwrap().into(),
                values(store, object)
                    .map(|(id, text)| (id.into(), text.into()))
                    .collect(),
            )
        })
        .collect()
}

#[test]
fn own_requirements_load_from_toml_and_rust_with_cross_resource_references() {
    let root = root();
    let requests = [
        LoadRequest {
            path: root.join("crates/reqif-rust/src/lib.rs"),
            locator_path: None,
            loader: &RustLoader,
        },
        LoadRequest {
            path: root.join("requirements/project.toml"),
            locator_path: None,
            loader: &TomlLoader,
        },
    ];
    let mut previous = None;
    for workers in [1, 2, 4] {
        let store =
            Store::join(load_resources(&requests, NonZeroUsize::new(workers).unwrap()).unwrap())
                .unwrap();
        assert_eq!(store.of_kind(N::SpecObject).count(), 7);
        assert_eq!(
            store
                .of_kind(N::SpecObject)
                .next()
                .unwrap()
                .1
                .string(A::Identifier),
            Some("REQ-RUST-SOURCE")
        );
        assert_eq!(store.sources()[0].path(), requests[0].path);
        assert!(store.find("DOC-CARGO-REQIF2").is_some());
        assert!(project_checks(&store).is_empty());
        let current = snapshot(&store);
        if let Some(previous) = previous {
            assert_eq!(current, previous);
        }
        previous = Some(current);
        for (_, object) in store.of_kind(N::SpecObject) {
            let source = store
                .sources()
                .iter()
                .find(|s| s.path() == object.location().path)
                .unwrap();
            let identifier = object
                .attributes()
                .iter()
                .find(|attribute| attribute.kind == A::Identifier)
                .unwrap();
            let span = identifier.location.span.clone().unwrap();
            assert_eq!(
                &source.buffer()[span],
                format!("\"{}\"", object.string(A::Identifier).unwrap())
            );
            let (_, verification) = values(&store, object)
                .find(|(id, _)| *id == "ATTR-VERIFICATION")
                .unwrap();
            assert!(
                root.join(verification.split_once("::").unwrap().0)
                    .is_file()
            );
        }
    }
}

#[test]
fn custom_policy_can_reject_an_otherwise_valid_store() {
    let requests = [LoadRequest {
        path: root().join("requirements/project.toml"),
        locator_path: None,
        loader: &TomlLoader,
    }];
    let mut fragments = load_resources(&requests, NonZeroUsize::MIN).unwrap();
    fragments.push(
        reqif_toml::load(LoadedSource::new(
            "policy.toml".into(),
            r#"
[[reqif.content.spec_objects]]
identifier = "REQ-POLICY"
last_change = "2026-09-07T00:00:00Z"
type = "TYPE-TOOL-REQUIREMENT"
"#
            .into(),
        ))
        .unwrap(),
    );
    let store = Store::join(fragments).unwrap();
    let errors = project_checks(&store);
    assert_eq!(errors.len(), 2);
    assert!(
        errors
            .iter()
            .all(|error| error.message.contains("REQ-POLICY"))
    );
    assert!(errors[0].location.as_ref().unwrap().span.is_some());
}
