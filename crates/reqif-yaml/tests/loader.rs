use reqif_core::{
    authoring::{AuthoringValue, AuthoringValueKind},
    events::Value,
    model::kinds::{ReqIfAssociationKind as R, ReqIfAttributeKind as A},
    source::LoadedSource,
    store::Store,
};

fn source(path: &str, text: &str) -> LoadedSource {
    LoadedSource::new(path.into(), text.into())
}

fn field<'a>(value: &'a AuthoringValue, key: &str) -> &'a AuthoringValue {
    let AuthoringValueKind::Table(fields) = &value.kind else {
        panic!("not a table")
    };
    &fields.iter().find(|(name, _)| name == key).unwrap().1
}

#[test]
fn compact_yaml_joins_with_native_values_and_locators() {
    let text = r#"reqif:
  datatype:
    - id: DT
      kind: string
  attribute-definition:
    - id: AD
      key: text
      datatype: DT
  spec-object-type:
    - id: TYPE
      attributes: [AD]
  spec-object:
    - id: REQ
      type: TYPE
      values:
        text: |
          café
          second line
"#;
    let resource = reqif_yaml::load(source("requirements.yaml", text)).unwrap();
    let declaration = resource
        .authoring
        .declarations
        .iter()
        .find(|declaration| declaration.family == "spec-object")
        .unwrap();
    assert_eq!(
        field(&declaration.value, "id").span,
        text.find("REQ\n").unwrap()..text.find("REQ\n").unwrap() + 3
    );
    assert!(matches!(
        &field(field(&declaration.value, "values"), "text").kind,
        AuthoringValueKind::Scalar(Value::String(value)) if value.as_ref() == "café\nsecond line\n"
    ));

    let store = Store::join(vec![resource]).unwrap();
    let object = store.node(store.find("REQ").unwrap()).unwrap();
    let alternative = object
        .children()
        .iter()
        .find(|child| child.role == R::AlternativeId)
        .unwrap();
    assert_eq!(
        store.node(alternative.node).unwrap().string(A::Identifier),
        Some("reqif-source:requirements.yaml#L13:C7")
    );
}

#[test]
fn embedded_offsets_apply_to_every_value() {
    let whole = "prefix λ\nlabel: café\nitem: [true, 12, 1.5]\n";
    let offset = whole.find("label:").unwrap();
    let source = source("doc.md", whole);
    let value = reqif_yaml::parse_value_at(&source, &whole[offset..], offset).unwrap();
    let item = field(&value, "item");
    let AuthoringValueKind::Array(values) = &item.kind else {
        panic!("not an array")
    };
    assert_eq!(&whole[values[0].span.clone()], "true");
    assert_eq!(&whole[values[1].span.clone()], "12");
    assert_eq!(&whole[values[2].span.clone()], "1.5");
}

#[test]
fn embedded_input_must_be_the_original_source_slice() {
    let source = source("doc.md", "before\na: b\n");
    let error = reqif_yaml::parse_value_at(&source, "a: c\n", 7)
        .unwrap_err()
        .remove(0);
    assert!(error.message.contains("original source range"));
}

#[test]
fn rejects_lossy_or_ambiguous_yaml_features() {
    for (text, expected) in [
        ("a: null\n", "null values"),
        ("a: &x value\n", "anchors"),
        ("a: !custom value\n", "tags"),
        ("a: .inf\n", "numeric form"),
        ("a: 01\n", "numeric form"),
        ("a: 1_000\n", "numeric form"),
        ("a: .5\n", "numeric form"),
        ("a: 1.\n", "numeric form"),
        ("a: 01.2\n", "numeric form"),
        ("a: 1e1_0\n", "numeric form"),
        ("a: True\n", "boolean form"),
        ("<<: {a: b}\n", "merge keys"),
        ("%YAML 1.2\n---\na: b\n", "directives"),
        ("a: one\na: two\n", "duplicate YAML key"),
    ] {
        let error = reqif_yaml::parse_value_at(&source("bad.yaml", text), text, 0)
            .unwrap_err()
            .remove(0);
        assert!(error.message.contains(expected), "{error:?}");
    }
}

#[test]
fn percent_at_the_start_of_a_quoted_continuation_is_not_a_directive() {
    let text = "a: \"first\n  %second\"\n";
    let value = reqif_yaml::parse_value_at(&source("quoted.yaml", text), text, 0).unwrap();
    assert!(matches!(
        &field(&value, "a").kind,
        AuthoringValueKind::Scalar(Value::String(value)) if value.contains("%second")
    ));
}

#[test]
fn rejects_aliases_and_multiple_documents() {
    let aliases = "a: *x\n";
    let error = reqif_yaml::parse_value_at(&source("bad.yaml", aliases), aliases, 0)
        .unwrap_err()
        .remove(0);
    assert!(error.message.contains("aliases") || error.message.contains("invalid YAML"));

    let documents = "---\na: b\n---\nc: d\n";
    let error = reqif_yaml::parse_value_at(&source("bad.yaml", documents), documents, 0)
        .unwrap_err()
        .remove(0);
    assert!(
        error.message.contains("multiple") || error.message.contains("invalid YAML"),
        "{}",
        error.message
    );
}
