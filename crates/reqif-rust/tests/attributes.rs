use reqif_core::{
    authoring::{AuthoringValue, AuthoringValueKind},
    events::Value,
    model::kinds::{ReqIfAssociationRole as R, ReqIfAttributeKind as A, ReqIfNodeKind as K},
    source::LoadedSource,
    store::Store,
};

const TYPES: &str = r#"
[reqif]
datatype = [{id = 'DT', kind = 'string'}]
attribute-definition = [
 {id = 'TEXT', key = 'text', datatype = 'DT'},
 {id = 'EVIDENCE', key = 'evidence', datatype = 'DT'}
]
spec-object-type = [{id = 'REQ', attributes = ['TEXT']}, {id = 'CODE', attributes = ['EVIDENCE']}]
spec-relation-type = [{id = 'TRACE'}]
[reqif.annotations.implementation]
macros = ['implements', 'project::covers']
type = 'CODE'
evidence = 'evidence'
relation_type = 'TRACE'
"#;

fn source(path: &str, text: &str) -> LoadedSource {
    LoadedSource::new(path.into(), text.into())
}

fn field<'a>(value: &'a AuthoringValue, key: &str) -> &'a AuthoringValue {
    let AuthoringValueKind::Table(fields) = &value.kind else {
        panic!("not a table")
    };
    &fields.iter().find(|(name, _)| name == key).unwrap().1
}

fn string(value: &AuthoringValue) -> &str {
    let AuthoringValueKind::Scalar(Value::String(value)) = &value.kind else {
        panic!("not a string")
    };
    value
}

#[test]
fn renamed_generic_paths_preserve_declaration_families() {
    for (name, family) in [
        ("reqif_spec", "spec-object"),
        ("reqif_relation", "spec-relation"),
        ("spec_object", "spec-object"),
        ("spec_relation", "spec-relation"),
        ("spec", "spec-object"),
        ("relation", "spec-relation"),
    ] {
        for prefix in ["", "reqif_macros::", "::reqif_macros::"] {
            let text = format!("#[{prefix}{name}(id = \"R\")] struct S;");
            let resource = reqif_rust::load(source("paths.rs", &text)).unwrap();
            assert_eq!(resource.authoring.declarations.len(), 1);
            assert_eq!(resource.authoring.declarations[0].family, family);
            assert!(resource.authoring.declarations[0].symbol.is_none());
        }
    }
}

#[test]
fn documentation_fences_lower_to_generic_declarations() {
    let text = "/// Requirement prose.\r\n/// ```reqif-spec\r\n/// id = \"A\"\r\n/// type = \"REQ\"\r\n/// values = { text = \"caf\\u00e9\", enabled = true, tags = [1, 2] }\r\n/// ```\r\nstruct A;\r\n\r\n/// ```reqif-relation\r\n/// id = \"R\"\r\n/// type = \"TRACE\"\r\n/// source = \"A\"\r\n/// target = \"A\"\r\n/// alternative_id = \"manual\"\r\n/// ```\r\nfn relation() {}\r\n";
    let resource = reqif_rust::load(source("docs.rs", text)).unwrap();
    assert_eq!(resource.authoring.declarations.len(), 2);
    assert_eq!(resource.authoring.declarations[0].family, "spec-object");
    assert_eq!(
        string(field(&resource.authoring.declarations[0].value, "id")),
        "A"
    );
    assert_eq!(
        string(field(
            field(&resource.authoring.declarations[0].value, "values"),
            "text"
        )),
        "café"
    );
    assert!(
        string(field(
            &resource.authoring.declarations[0].value,
            "alternative_id"
        ))
        .contains("#L2:C5")
    );
    assert_eq!(resource.authoring.declarations[1].family, "spec-relation");
    assert_eq!(
        string(field(
            &resource.authoring.declarations[1].value,
            "alternative_id"
        )),
        "manual"
    );
}

#[test]
fn documentation_fence_errors_and_unsupported_sites_are_handled() {
    let conflict = "#[reqif_macros::spec_object(id = \"A\")]\n/// ```reqif-spec\n/// id = \"B\"\n/// ```\nstruct A;";
    let Err(errors) = reqif_rust::load(source("conflict.rs", conflict)) else {
        panic!("expected conflict")
    };
    assert!(errors[0].message.contains("cannot combine"));
    let unterminated = "/// ```reqif-spec\n/// id = \"A\"\nstruct A;";
    let Err(errors) = reqif_rust::load(source("bad.rs", unterminated)) else {
        panic!("expected unterminated fence")
    };
    assert!(errors[0].message.contains("unterminated"));
    let ignored = "struct S { #[doc = \"```reqif-spec\\nid = \\\"F\\\"\\n```\"] field: u8 }\nmacro_rules! hidden { () => { /// ```reqif-spec\n /// id = \"X\"\n /// ```\n struct X; } }";
    assert!(
        reqif_rust::load(source("ignored.rs", ignored))
            .unwrap()
            .authoring
            .declarations
            .is_empty()
    );
}

#[test]
fn generic_attributes_preserve_original_provenance_and_explicit_alternative_ids() {
    let text = concat!(
        "\u{feff}#!/usr/bin/env rust-script\r\n// café\r\n",
        "#[::reqif_macros::reqif_spec(id = \"A\", type = \"REQ\", values(text = \"caf\\u{e9}\"))]\r\n",
        "struct A;\r\n",
        "#[reqif_spec(id = \"B\", type = \"REQ\", alternative_id = \"manual\")] fn b() {}\r\n",
        "impl A {\r\n",
        "  #[reqif_macros::reqif_relation(id = \"REL\", type = \"TRACE\", source = \"A\", target = \"B\")] fn link() {}\r\n",
        "}\r\n"
    );
    let resource = reqif_rust::load(source("src/my file.rs", text)).unwrap();
    assert_eq!(resource.authoring.declarations.len(), 3);
    assert!(resource.authoring.annotations.is_empty());
    for declaration in &resource.authoring.declarations {
        assert!(declaration.symbol.is_none());
        assert!(text[declaration.value.span.clone()].starts_with("#["));
    }
    let a = &resource.authoring.declarations[0].value;
    assert_eq!(
        string(field(a, "alternative_id")),
        "reqif-source:src/my%20file.rs#L3:C1"
    );
    let value = field(field(a, "values"), "text");
    assert_eq!(string(value), "café");
    assert_eq!(&text[value.span.clone()], "\"caf\\u{e9}\"");
    assert_eq!(
        string(field(
            &resource.authoring.declarations[1].value,
            "alternative_id"
        )),
        "manual"
    );
    assert_eq!(
        string(field(
            &resource.authoring.declarations[2].value,
            "alternative_id"
        )),
        "reqif-source:src/my%20file.rs#L7:C3"
    );
    let store = Store::join(vec![
        resource,
        reqif_toml::load(source("types.toml", TYPES)).unwrap(),
    ])
    .unwrap();
    assert_eq!(store.of_kind(K::SpecObject).count(), 2);
    assert_eq!(store.sources().len(), 2);
    assert_eq!(store.of_kind(K::AlternativeId).count(), 9);
    for (id, expected) in [
        ("A", "reqif-source:src/my%20file.rs#L3:C1"),
        ("B", "manual"),
        ("REL", "reqif-source:src/my%20file.rs#L7:C3"),
    ] {
        let node = store.node(store.find(id).unwrap()).unwrap();
        let alternatives: Vec<_> = node
            .children()
            .iter()
            .filter(|child| child.role == R::AlternativeId)
            .collect();
        assert_eq!(alternatives.len(), 1);
        assert_eq!(
            store
                .node(alternatives[0].node)
                .unwrap()
                .string(A::Identifier),
            Some(expected)
        );
    }
    for id in ["DT", "TEXT", "EVIDENCE", "REQ", "CODE", "TRACE"] {
        let node = store.node(store.find(id).unwrap()).unwrap();
        let alternatives: Vec<_> = node
            .children()
            .iter()
            .filter(|child| child.role == R::AlternativeId)
            .collect();
        assert_eq!(alternatives.len(), 1);
        let alternative = store.node(alternatives[0].node).unwrap();
        assert!(
            alternative
                .string(A::Identifier)
                .unwrap()
                .starts_with("reqif-source:types.toml#L")
        );
        assert_eq!(alternative.location().path.to_str(), Some("types.toml"));
        assert_eq!(alternative.location().span, node.location().span);
    }
    let relation = store.node(store.find("REL").unwrap()).unwrap();
    assert_eq!(relation.reference(R::Source), store.find("A"));
    assert_eq!(relation.reference(R::Target), store.find("B"));
    let (_, value) = store.of_kind(K::AttributeValueString).next().unwrap();
    let location = &value
        .attributes()
        .iter()
        .find(|a| a.kind == A::TheValue)
        .unwrap()
        .location;
    assert_eq!(location.path.to_str(), Some("src/my file.rs"));
    assert_eq!(&text[location.span.clone().unwrap()], "\"caf\\u{e9}\"");
}

#[test]
fn ordinary_items_are_visited_once_but_fields_parameters_and_opaque_tokens_are_not() {
    let text = r#"
        #[reqif_spec(id = "M", type = "REQ")] mod m {
            #[reqif_spec(id = "S", type = "REQ")] struct S {
                #[reqif_spec(id = "IGNORED-FIELD")] field: u8
            }
            #[reqif_spec(id = "E", type = "REQ")] enum E { V }
            #[reqif_spec(id = "T", type = "REQ")] trait T {}
            #[reqif_spec(id = "C", type = "REQ")] const C: T = reqif! {id: "NATIVE", type: "REQ"};
            #[reqif_spec(id = "V", type = "REQ")] static V: u8 = 0;
            #[reqif_spec(id = "F", type = "REQ")] fn f(#[reqif_spec(id = "IGNORED-PARAM")] x: u8) {}
            #[reqif_spec(id = "I", type = "REQ")] impl S {
                #[reqif_spec(id = "METHOD", type = "REQ")] fn method() {}
            }
        }
        opaque! { #[reqif_spec(id = "IGNORED-OPAQUE")] struct X; }
        macro_rules! template { () => { #[reqif_spec(id = "IGNORED-TEMPLATE")] struct X; } }
        #[other::reqif_spec(id = "IGNORED-PATH")] struct Other;
        use reqif_macros::reqif_spec as alias;
        #[alias(id = "IGNORED-ALIAS")] struct Alias;
    "#;
    let resource = reqif_rust::load(source("items.rs", text)).unwrap();
    let objects: Vec<_> = resource
        .authoring
        .declarations
        .iter()
        .filter(|d| d.family == "spec-object")
        .collect();
    assert_eq!(objects.len(), 10);
    assert_eq!(
        objects
            .iter()
            .filter_map(|d| d.symbol.as_deref())
            .collect::<Vec<_>>(),
        ["m::C"]
    );
    let store = Store::join(vec![
        resource,
        reqif_toml::load(source("types.toml", TYPES)).unwrap(),
    ])
    .unwrap();
    assert_eq!(store.of_kind(K::SpecObject).count(), 10);
}

#[test]
fn project_annotations_and_explicit_trace_generate_objects_and_relations() {
    let text = r#"
        mod m {
            const REQ: T = reqif! { id: "R", type: "REQ" };
            #[implements(REQ)] struct Service;
            #[::project::covers(m::REQ)] fn work() {}
            impl Service {
                #[reqif_macros::trace(profile = "implementation", target = REQ)] fn method() {}
            }
            #[trace(target = ::m::REQ, profile = "implementation")] fn explicit() {}
        }
        use project::covers as alias;
        #[alias(MISSING)] fn ignored() {}
        #[other::covers(MISSING)] fn also_ignored() {}
    "#;
    // A legacy profile with the same bare name must not override registration.
    let types = format!(
        "{TYPES}\n[reqif.annotations.implements]\ntype = 'CODE'\nrelation_type = 'TRACE'\n"
    );
    let resource = reqif_rust::load(source("project.rs", text)).unwrap();
    let candidates: Vec<_> = resource
        .authoring
        .declarations
        .iter()
        .filter(|d| d.family == "annotation-use")
        .collect();
    assert_eq!(
        string(field(&candidates[1].value, "path")),
        "project::covers"
    );
    for candidate in &candidates[..4] {
        assert_eq!(string(field(&candidate.value, "target")), "m::REQ");
        assert_eq!(
            field(&candidate.value, "symbolic").kind,
            AuthoringValueKind::Scalar(Value::Boolean(true))
        );
    }
    assert_eq!(
        &text[field(&candidates[1].value, "target").span.clone()],
        "m::REQ"
    );
    let store = Store::join(vec![
        resource,
        reqif_toml::load(source("types.toml", &types)).unwrap(),
    ])
    .unwrap();
    assert_eq!(store.of_kind(K::SpecObject).count(), 5);
    assert_eq!(store.of_kind(K::SpecRelation).count(), 4);
    let evidence: Vec<_> = store
        .of_kind(K::AttributeValueString)
        .map(|(_, n)| n.string(A::TheValue).unwrap())
        .collect();
    assert_eq!(
        evidence,
        [
            "project.rs::m::Service",
            "project.rs::m::work",
            "project.rs::m::Service::method",
            "project.rs::m::explicit"
        ]
    );
}

#[test]
fn arbitrary_attributes_defer_errors_and_do_not_generate_headers() {
    let text = "#[derive(Clone, Debug)] #[cfg(any())] struct S; #[test] #[unregistered(call())] fn test() {}";
    let resource = reqif_rust::load(source("ordinary.rs", text)).unwrap();
    assert_eq!(resource.authoring.declarations.len(), 6);
    assert!(
        resource
            .authoring
            .declarations
            .iter()
            .all(|d| matches!(d.family.as_str(), "annotation-use" | "declaration-use"))
    );
    let errors = Store::join(vec![resource]).err().unwrap();
    assert!(
        errors.iter().any(|e| e.message.contains("header")),
        "{errors:?}"
    );
    let store = Store::join(vec![
        reqif_rust::load(source("ordinary.rs", text)).unwrap(),
        reqif_toml::load(source("types.toml", TYPES)).unwrap(),
    ])
    .unwrap();
    assert_eq!(store.of_kind(K::SpecObject).count(), 0);
    for target in ["", "call()", "A B", "A::<T>", "1", "\"R\"suffix"] {
        let text = format!("#[project::covers({target})] struct S;");
        let resource = reqif_rust::load(source("bad.rs", &text)).unwrap();
        let errors = Store::join(vec![
            resource,
            reqif_toml::load(source("types.toml", TYPES)).unwrap(),
        ])
        .err()
        .unwrap();
        assert!(
            errors[0].message.contains("annotation expects"),
            "{errors:?}"
        );
        let location = errors[0].location.as_ref().unwrap();
        assert_eq!(location.path.to_str(), Some("bad.rs"));
        assert!(text[location.span.clone().unwrap()].starts_with("#[project::covers("));
    }
}

#[test]
fn project_declaration_profiles_lower_objects_and_target_lists() {
    let config = r#"
[reqif]
datatype = [{id = 'DT', kind = 'string'}]
attribute-definition = [
  {id = 'TEXT', key = 'text', datatype = 'DT'},
  {id = 'EVIDENCE', key = 'evidence', datatype = 'DT'}
]
spec-object-type = [{id = 'REQ', attributes = ['TEXT']}, {id = 'CODE', attributes = ['EVIDENCE']}]
spec-relation-type = [{id = 'REFINES'}]
spec-object = [
  {id = 'A', type = 'REQ', values = {text = 'a'}},
  {id = 'B', type = 'REQ', values = {text = 'b'}}
]
[reqif.declarations.implementation]
macros = ['project::implementation']
kind = 'spec-object'
object_type = 'CODE'
relations = {refines = 'REFINES'}
"#;
    let rust = "#[project::implementation(id = \"CODE-1\", values(evidence = \"source\"), refines = [\"A\", \"B\"])] fn implementation() {}";
    let store = Store::join(vec![
        reqif_toml::load(source("profile.toml", config)).unwrap(),
        reqif_rust::load(source("implementation.rs", rust)).unwrap(),
    ])
    .unwrap();
    assert!(store.find("CODE-1").is_some());
    assert_eq!(store.of_kind(K::SpecObject).count(), 3);
    assert_eq!(store.of_kind(K::SpecRelation).count(), 2);
}

#[test]
fn reserved_generic_attribute_syntax_errors_are_immediate() {
    for attribute in [
        "reqif_spec()",
        "reqif_spec(id = 1)",
        "reqif_spec(id = \"A\", id = \"B\")",
        "reqif_macros::reqif_relation(id = concat!(\"R\"))",
        "reqif_spec(id = \"R\", values(text = call()))",
        "trace(profile = \"implementation\")",
        "reqif_macros::trace(target = R)",
        "trace(profile = \"implementation\", target = call())",
    ] {
        let text = format!("#[{attribute}] struct S;");
        assert!(
            reqif_rust::load(source("bad.rs", &text)).is_err(),
            "{attribute}"
        );
    }
}
