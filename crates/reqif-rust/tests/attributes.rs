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
fn documentation_fences_lower_to_declarations_with_locators() {
    let text = "/// Requirement prose.\r\n/// ```reqif-spec\r\n/// id = \"A\"\r\n/// type = \"REQ\"\r\n/// values = { text = \"caf\\u00e9\" }\r\n/// ```\r\nstruct A;\r\n\r\n/// ```reqif-relation\r\n/// id = \"R\"\r\n/// type = \"TRACE\"\r\n/// source = \"A\"\r\n/// target = \"A\"\r\n/// alternative_id = \"manual\"\r\n/// ```\r\nfn relation() {}\r\n";
    let resource = reqif_rust::load(source("src/my file.rs", text)).unwrap();
    assert_eq!(resource.authoring.declarations.len(), 2);
    assert_eq!(resource.authoring.declarations[0].family, "spec-object");
    assert_eq!(
        string(field(&resource.authoring.declarations[0].value, "id")),
        "A"
    );
    assert_eq!(
        string(field(
            &resource.authoring.declarations[0].value,
            "alternative_id"
        )),
        "reqif-source:src/my%20file.rs#L2:C5"
    );
    assert_eq!(resource.authoring.declarations[1].family, "spec-relation");
    assert_eq!(
        string(field(
            &resource.authoring.declarations[1].value,
            "alternative_id"
        )),
        "manual"
    );

    let store = Store::join(vec![
        resource,
        reqif_toml::load(source("types.toml", TYPES)).unwrap(),
    ])
    .unwrap();
    let relation = store.node(store.find("R").unwrap()).unwrap();
    assert_eq!(relation.reference(R::Source), store.find("A"));
    assert_eq!(relation.reference(R::Target), store.find("A"));
}

#[test]
fn documentation_fence_errors_and_unsupported_sites_are_handled() {
    let unterminated = "/// ```reqif-spec\n/// id = \"A\"\nstruct A;";
    let Err(errors) = reqif_rust::load(source("bad.rs", unterminated)) else {
        panic!("expected an unterminated fence error")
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
fn configured_project_annotations_generate_typed_evidence() {
    let text = r#"
        /// ```reqif-spec
        /// id = "A"
        /// type = "REQ"
        /// values = { text = "requirement" }
        /// ```
        struct Requirement;
        #[implements("A")] struct Service;
        #[::project::covers("A")] fn work() {}
        #[unregistered(call())] fn ignored() {}
    "#;
    let store = Store::join(vec![
        reqif_rust::load(source("project.rs", text)).unwrap(),
        reqif_toml::load(source("types.toml", TYPES)).unwrap(),
    ])
    .unwrap();
    assert_eq!(store.of_kind(K::SpecObject).count(), 3);
    assert_eq!(store.of_kind(K::SpecRelation).count(), 2);
    let evidence: Vec<_> = store
        .of_kind(K::AttributeValueString)
        .filter_map(|(_, node)| node.string(A::TheValue))
        .filter(|value| value.starts_with("project.rs::"))
        .collect();
    assert_eq!(evidence, ["project.rs::Service", "project.rs::work"]);
}

#[test]
fn selected_annotation_errors_are_deferred_until_join() {
    let rust = "#[project::covers(call())] struct Service;";
    let resource = reqif_rust::load(source("bad.rs", rust)).unwrap();
    let Err(errors) = Store::join(vec![
        resource,
        reqif_toml::load(source("types.toml", TYPES)).unwrap(),
    ]) else {
        panic!("expected a selected annotation error")
    };
    assert!(errors[0].message.contains("expected string literal"));
    assert_eq!(
        errors[0].location.as_ref().unwrap().path.to_str(),
        Some("bad.rs")
    );
}
