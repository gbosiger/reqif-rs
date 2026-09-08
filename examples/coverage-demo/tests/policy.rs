use std::{num::NonZeroUsize, path::PathBuf};

use reqif_core::{
    loader::{LoadRequest, load_resources},
    model::kinds::{ReqIfAssociationRole as R, ReqIfAttributeKind as A, ReqIfNodeKind as N},
    source::LoadedSource,
    store::{Diagnostic, Store},
};
use reqif_rust::RustLoader;
use reqif_toml::TomlLoader;

fn load(extra: &str) -> Result<Store, Vec<Diagnostic>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let requests = [
        LoadRequest {
            path: root.join("requirements.toml"),
            locator_path: None,
            loader: &TomlLoader,
        },
        LoadRequest {
            path: root.join("src/lib.rs"),
            locator_path: None,
            loader: &RustLoader,
        },
    ];
    let mut resources = load_resources(&requests, NonZeroUsize::new(2).unwrap()).unwrap();
    if !extra.is_empty() {
        resources.push(
            reqif_toml::load(LoadedSource::new(
                "policy-fixture.toml".into(),
                extra.into(),
            ))
            .unwrap(),
        );
    }
    Store::join(resources)
}

// Core checks SpecObject endpoints; project policy checks their project types.
fn coverage_policy(store: &Store) -> Vec<String> {
    let mut errors = Vec::new();
    for (_, relation) in store.of_kind(N::SpecRelation) {
        if !["TYPE-DEMO-IMPLEMENTS", "TYPE-DEMO-TESTS"]
            .iter()
            .any(|kind| relation.reference(R::Type) == store.find(kind))
        {
            continue;
        }
        for (role, expected) in [
            (R::Source, "TYPE-DEMO-COVERAGE"),
            (R::Target, "TYPE-DEMO-REQUIREMENT"),
        ] {
            let endpoint = store.node(relation.reference(role).unwrap()).unwrap();
            if endpoint.reference(R::Type) != store.find(expected) {
                errors.push(format!(
                    "{} {role:?} must have type {expected}",
                    relation.string(A::Identifier).unwrap()
                ));
            }
        }
    }
    errors
}

fn assert_demo(store: &Store) {
    assert_eq!(store.of_kind(N::Header).count(), 1);
    assert_eq!(store.of_kind(N::SpecObject).count(), 5);
    assert_eq!(store.of_kind(N::SpecRelation).count(), 5);
    assert_eq!(store.nodes().count(), 44);
    assert_eq!(store.of_kind(N::AlternativeId).count(), 18);
    let user_requirement_id = store.find("SWS-DEMO-USER-ADD").unwrap();
    let software_requirement_id = store.find("SWRS-DEMO-ADD").unwrap();
    let return_requirement_id = store.find("SWRS-DEMO-RETURN").unwrap();
    for (id, text) in [
        (
            user_requirement_id,
            "The crate shall provide users with addition of two u32 operands.",
        ),
        (
            software_requirement_id,
            "Adder shall return the sum of two u32 operands as a u64 without overflow.",
        ),
        (
            return_requirement_id,
            "Adder shall preserve the full u32 addition result in its u64 return value.",
        ),
    ] {
        let requirement = store.node(id).unwrap();
        assert_eq!(
            requirement.reference(R::Type),
            store.find("TYPE-DEMO-REQUIREMENT")
        );
        let value = requirement
            .children()
            .iter()
            .filter(|child| child.role == R::Values)
            .filter_map(|child| store.node(child.node))
            .find(|node| node.reference(R::Definition) == store.find("ATTR-DEMO-STATEMENT"))
            .unwrap();
        assert_eq!(value.string(A::TheValue), Some(text));
    }

    let source = include_str!("../src/lib.rs");
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs");
    let locator = |marker: &str, occurrence: usize| {
        let (line, text) = source
            .lines()
            .enumerate()
            .filter(|(_, text)| text.contains(marker))
            .nth(occurrence)
            .unwrap();
        format!(
            "reqif-source:{}#L{}:C{}",
            path.display(),
            line + 1,
            text.find(marker).unwrap() + 1
        )
    };
    let alternative_id = |id| {
        let node = store.node(id).unwrap();
        let children: Vec<_> = node
            .children()
            .iter()
            .filter(|child| child.role == R::AlternativeId)
            .collect();
        assert_eq!(children.len(), 1);
        store
            .node(children[0].node)
            .unwrap()
            .string(A::Identifier)
            .unwrap()
            .to_owned()
    };
    let toml = include_str!("../requirements.toml");
    let toml_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("requirements.toml");
    for (id, kind) in [
        ("DT-DEMO-TEXT", N::DatatypeDefinitionString),
        ("ATTR-DEMO-STATEMENT", N::AttributeDefinitionString),
        ("ATTR-DEMO-KIND", N::AttributeDefinitionString),
        ("TYPE-DEMO-REQUIREMENT", N::SpecObjectType),
        ("TYPE-DEMO-COVERAGE", N::SpecObjectType),
        ("TYPE-DEMO-IMPLEMENTS", N::SpecRelationType),
        ("TYPE-DEMO-TESTS", N::SpecRelationType),
        ("TYPE-DEMO-REFINES", N::SpecRelationType),
    ] {
        let node_id = store.find(id).unwrap();
        assert_eq!(store.node(node_id).unwrap().kind(), kind);
        let (line, text) = toml
            .lines()
            .enumerate()
            .find(|(_, text)| text.contains(&format!("id = \"{id}\"")))
            .unwrap();
        assert_eq!(
            alternative_id(node_id),
            format!(
                "reqif-source:{}#L{}:C{}",
                toml_path.display(),
                line + 1,
                text.find('{').unwrap() + 1,
            )
        );
        if kind == N::AttributeDefinitionString {
            assert_eq!(
                store.node(node_id).unwrap().reference(R::Type),
                store.find("DT-DEMO-TEXT")
            );
        }
    }
    assert_eq!(
        alternative_id(user_requirement_id),
        locator("#[specifies(", 0)
    );
    assert_eq!(
        alternative_id(software_requirement_id),
        locator("#[specifies(", 1)
    );
    assert_eq!(
        alternative_id(return_requirement_id),
        locator("#[specifies(", 2)
    );
    let refines_relations: Vec<_> = store
        .of_kind(N::SpecRelation)
        .filter(|(_, node)| node.reference(R::Type) == store.find("TYPE-DEMO-REFINES"))
        .collect();
    assert_eq!(refines_relations.len(), 2);
    for (index, (relation_id, relation)) in refines_relations.iter().enumerate() {
        assert_eq!(relation.reference(R::Target), Some(user_requirement_id));
        assert_eq!(
            alternative_id(*relation_id),
            locator("#[specifies(", index + 1)
        );
    }
    for (relation_type, kind, marker, targets) in [
        (
            "TYPE-DEMO-IMPLEMENTS",
            "implementation",
            "#[implements(\"",
            vec![software_requirement_id],
        ),
        (
            "TYPE-DEMO-TESTS",
            "test",
            "#[tests(\"",
            vec![software_requirement_id, return_requirement_id],
        ),
    ] {
        let relations: Vec<_> = store
            .of_kind(N::SpecRelation)
            .filter(|(_, node)| node.reference(R::Type) == store.find(relation_type))
            .collect();
        assert_eq!(relations.len(), targets.len());
        assert_eq!(
            relations
                .iter()
                .map(|(_, relation)| relation.reference(R::Target).unwrap())
                .collect::<Vec<_>>(),
            targets
        );
        let evidence_id = relations[0].1.reference(R::Source).unwrap();
        assert!(
            relations
                .iter()
                .all(|(_, relation)| relation.reference(R::Source) == Some(evidence_id))
        );
        let evidence = store.node(evidence_id).unwrap();
        assert_eq!(
            evidence.reference(R::Type),
            store.find("TYPE-DEMO-COVERAGE")
        );
        let value = evidence
            .children()
            .iter()
            .filter(|child| child.role == R::Values)
            .filter_map(|child| store.node(child.node))
            .find(|node| node.reference(R::Definition) == store.find("ATTR-DEMO-KIND"))
            .unwrap();
        assert_eq!(value.string(A::TheValue), Some(kind));
        for id in std::iter::once(evidence_id).chain(relations.iter().map(|(id, _)| *id)) {
            assert_eq!(alternative_id(id), locator(marker, 0));
            let identifier = store.node(id).unwrap().string(A::Identifier).unwrap();
            assert_eq!(identifier.len(), 38);
            assert!(identifier.starts_with(if id == evidence_id { "C_" } else { "R_" }));
            let uuid = &identifier[2..];
            for (index, byte) in uuid.bytes().enumerate() {
                if [8, 13, 18, 23].contains(&index) {
                    assert_eq!(byte, b'-');
                } else {
                    assert!(byte.is_ascii_hexdigit());
                }
            }
            assert_eq!(&uuid[14..15], "5");
            assert!(matches!(uuid.as_bytes()[19], b'8' | b'9' | b'a' | b'b'));
        }
    }
    for (_, object) in store.of_kind(N::SpecObject) {
        assert_eq!(object.string(A::LastChange), Some("2026-09-08T00:00:00Z"));
    }
    assert!(coverage_policy(store).is_empty());
}

#[test]
fn actual_sources_and_xml_preserve_typed_coverage_and_locators() {
    let store = load("").unwrap();
    assert_eq!(store.sources().len(), 2);
    assert_demo(&store);
    let mut xml = Vec::new();
    reqif_xml::write(&store, &mut xml).unwrap();
    let resource = reqif_xml::load(LoadedSource::new(
        "roundtrip.reqif".into(),
        String::from_utf8(xml).unwrap(),
    ))
    .unwrap();
    let imported = Store::join(vec![resource]).unwrap();
    assert_eq!(imported.nodes().count(), store.nodes().count());
    assert_eq!(imported.sources().len(), 1);
    assert_demo(&imported);
}

#[test]
fn policy_rejects_wrong_project_endpoint_types() {
    for (source, target, role, expected) in [
        (
            "SWS-DEMO-USER-ADD",
            "SWRS-DEMO-ADD",
            "Source",
            "TYPE-DEMO-COVERAGE",
        ),
        (
            "MANUAL-EVIDENCE",
            "MANUAL-EVIDENCE",
            "Target",
            "TYPE-DEMO-REQUIREMENT",
        ),
    ] {
        let store = load(&format!(
            "[reqif]\nspec-object = [{{id = 'MANUAL-EVIDENCE', type = 'TYPE-DEMO-COVERAGE', values = {{kind = 'test'}}}}]\n\
             spec-relation = [{{id = 'MANUAL-REL', type = 'TYPE-DEMO-TESTS', source = '{source}', target = '{target}'}}]"
        )).unwrap();
        assert_eq!(
            coverage_policy(&store),
            [format!("MANUAL-REL {role} must have type {expected}")]
        );
    }
}

#[test]
fn core_rejects_missing_relation_targets() {
    let errors = load("[reqif]\nspec-relation = [{id = 'MISSING-REL', type = 'TYPE-DEMO-TESTS', source = 'SWRS-DEMO-ADD', target = 'MISSING-TARGET'}]").err().expect("missing target must fail core validation");
    assert!(
        errors
            .iter()
            .any(|error| error.to_string().contains("MISSING-TARGET"))
    );
}
