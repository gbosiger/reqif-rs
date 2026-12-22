use reqif_core::{
    authoring::{AuthoringValue, AuthoringValueKind},
    events::Value,
    model::kinds::{ReqIfAssociationKind as R, ReqIfAttributeKind as A},
    source::LoadedSource,
    store::{ResourceStore, Store},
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
fn malformed_declaration_sequence_points_to_the_invalid_member() {
    for (text, token) in [
        (
            "reqif:\n  datatype: [{kind: string, id: DT, long_name: café}, 9]\n",
            "9",
        ),
        (
            "reqif:\n  datatype:\n  - |\n  - {id: T, kind: string}\n",
            "|",
        ),
    ] {
        assert_load_error(text, token, "expected a YAML sequence of mappings");
    }
}

#[test]
fn embedded_alternative_id_error_points_to_the_empty_block_scalar_header() {
    let text = "Préface 🧪\nreqif:\r\n  datatype:\r\n    - id: T\r\n      kind: string\r\n      long_name: café\r\n      alternative_id:\r\n        'typo': >-2 # another >-2\r\n\r\n        identifier: ALT\r\n";
    let offset = text.find("reqif:").unwrap();
    let source = source("requirements.md", text);
    let authoring = reqif_yaml::parse_authoring_at(&source, &text[offset..], offset).unwrap();
    let mut resource = ResourceStore::new(source);
    resource.append_authoring(authoring);

    let Err(mut errors) = Store::join(vec![resource]) else {
        panic!("joined a declaration with an unknown alternative_id field");
    };
    let error = errors.remove(0);
    assert!(error.message.contains("unknown alternative_id field"));
    let start = text.find(">-2").unwrap();
    assert_eq!(error.location.unwrap().span, Some(start..start + 3));
}

#[test]
fn empty_block_scalar_spans_exclude_other_values_and_comments() {
    let text = "before: |\n  content\n'quoted | # marker': |- # not this |-\nafter: 9\n";
    let value = reqif_yaml::parse_value_at(&source("requirements.yaml", text), text, 0).unwrap();
    assert_eq!(&text[field(&value, "before").span.clone()], "content\n");
    let start = text.find("|-").unwrap();
    assert_eq!(field(&value, "quoted | # marker").span, start..start + 2);
    assert_eq!(&text[field(&value, "after").span.clone()], "9");

    let text = "|\n...\n";
    let value = reqif_yaml::parse_value_at(&source("requirements.yaml", text), text, 0).unwrap();
    assert_eq!(value.span, 0..1);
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

#[test]
fn directives_after_comments_and_document_end_markers_point_to_percent() {
    for prelude in ["# café\r", "...\n", "# café\r\n... # comment\r\n"] {
        let text = format!("{prelude}%YAML 1.2\n---\nreqif: {{}}\n");
        assert_load_error(&text, "%", "YAML directives are not supported");
    }

    let text = "reqif: {defaults: {title: '... %YAML'}}\n";
    assert!(reqif_yaml::load(source("requirements.yaml", text)).is_ok());
    let text = "reqif:\n  defaults:\n    title: |-\n      %YAML 1.2\n";
    assert!(reqif_yaml::load(source("requirements.yaml", text)).is_ok());
}

#[test]
fn rejects_forbidden_raw_characters_without_truncating_the_source() {
    for character in ['\0', '\u{1}', '\u{7f}', '\u{80}', '\u{fffe}'] {
        let text = format!("reqif: {{defaults: {{title: café}}}}\n{character}---\nreqif: {{}}\n");
        assert_load_error(&text, &character.to_string(), "invalid raw YAML character");
    }
    let text = "reqif: {defaults: {title: 'café\u{1}text'}}\n";
    assert_load_error(text, "\u{1}", "invalid raw YAML character");

    let text = r#"title: "café\0text""#;
    let value = reqif_yaml::parse_value_at(&source("requirements.yaml", text), text, 0).unwrap();
    assert!(matches!(
        &field(&value, "title").kind,
        AuthoringValueKind::Scalar(Value::String(value)) if value.as_ref() == "café\0text"
    ));
}

#[test]
fn a_file_bom_preserves_original_spans_and_quoted_bom_content() {
    let text = "\u{feff}reqif: {spec-object-type: [{id: T, long_name: 'café\u{feff} 🧪'}]}\n";
    let resource = reqif_yaml::load(source("requirements.yaml", text)).unwrap();
    let declaration = &resource.authoring.declarations[0];
    let name = field(&declaration.value, "long_name");
    assert_eq!(&text[name.span.clone()], "'café\u{feff} 🧪'");
    assert!(matches!(
        &name.kind,
        AuthoringValueKind::Scalar(Value::String(value)) if value.as_ref() == "café\u{feff} 🧪"
    ));
    let locator = field(&declaration.value, "alternative_id");
    assert!(matches!(
        &locator.kind,
        AuthoringValueKind::Scalar(Value::String(value))
            if value.as_ref() == "reqif-source:requirements.yaml#L1:C29"
    ));
    assert!(Store::join(vec![resource]).is_ok());
}

#[test]
fn a_file_bom_does_not_hide_a_directive_or_another_bom() {
    assert_load_error(
        "\u{feff}%YAML 1.2\n---\nreqif: {}\n",
        "%",
        "YAML directives are not supported",
    );
    let text = "\u{feff}\u{feff}reqif: {}\n";
    let Err(errors) = reqif_yaml::load(source("requirements.yaml", text)) else {
        panic!("a second BOM unexpectedly loaded");
    };
    assert!(errors[0].message.contains("UTF-8 BOM"));
    assert_eq!(errors[0].location.as_ref().unwrap().span, Some(3..6));
}

fn assert_load_error(text: &str, token: &str, message: &str) {
    let Err(errors) = reqif_yaml::load(source("requirements.yaml", text)) else {
        panic!("unexpectedly loaded {text:?}");
    };
    assert_eq!(errors.len(), 1);
    let error = &errors[0];
    assert!(error.message.contains(message), "{error}");
    let start = text.find(token).unwrap();
    assert_eq!(
        error.location.as_ref().unwrap().span,
        Some(start..start + token.len()),
        "{error}"
    );
}
