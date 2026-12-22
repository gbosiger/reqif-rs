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
fn a_file_bom_preserves_the_first_fence_and_its_source_location() {
    let text = "\u{feff}```{reqif-yaml}\r\n\
        reqif: {spec-object-type: [{id: T, long_name: 'café\u{feff} 🧪'}]}\r\n\
        ```";
    let resource = reqif_md::load(source("design.md", text)).unwrap();
    assert_eq!(resource.authoring.declarations.len(), 1);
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
            if value.as_ref() == "reqif-source:design.md#L2:C28"
    ));
    assert!(Store::join(vec![resource]).is_ok());
}

#[test]
fn a_second_file_bom_reports_its_original_bytes() {
    let text = "\u{feff}\u{feff}```{reqif-spec}\nid: REQ\ntype: T\n```";
    let Err(errors) = reqif_md::load(source("design.md", text)) else {
        panic!("a second file BOM unexpectedly loaded");
    };
    assert_eq!(errors.len(), 1);
    let error = &errors[0];
    assert!(error.message.contains("UTF-8 BOM"), "{error}");
    assert_eq!(error.location.as_ref().unwrap().span, Some(3..6));
}

#[test]
fn embedded_yaml_rejects_a_leading_bom_at_its_original_bytes() {
    for (fence, mapping) in [("reqif-yaml", "reqif: {}"), ("reqif-spec", "id: REQ")] {
        let text = format!("# café 🧪\r\n\r\n```{{{fence}}}\r\n\u{feff}{mapping}\r\n```\r\n");
        assert_embedded_yaml_error(&text, "\u{feff}", "UTF-8 BOM");
    }

    let text = "\u{feff}```{reqif-yaml}\r\n\u{feff}reqif: {}\r\n```\r\n";
    let Err(errors) = reqif_md::load(source("design.md", text)) else {
        panic!("an embedded BOM unexpectedly loaded");
    };
    assert!(errors[0].message.contains("UTF-8 BOM"));
    let body_start = text.find("\r\n").unwrap() + 2;
    assert_eq!(
        errors[0].location.as_ref().unwrap().span,
        Some(body_start..body_start + 3),
    );
}

#[test]
fn embedded_yaml_rejects_hidden_directives_and_forbidden_raw_characters() {
    let mapping = "reqif: {defaults: {title: café}}";
    let document_prefix = "# café 🧪\r\n\r\n```{reqif-yaml}\r\n";
    for prelude in ["# café\r", "...\n"] {
        let text = format!("{document_prefix}{prelude}%YAML 1.2\n---\n{mapping}\n```\n");
        assert_embedded_yaml_error(&text, "%", "YAML directives are not supported");
    }
    for (fence, mapping) in [("reqif-yaml", mapping), ("reqif-spec", "id: REQ")] {
        let text = format!("# café 🧪\r\n\r\n```{{{fence}}}\r\n{mapping}\n\0---\n{mapping}\n```\n");
        assert_embedded_yaml_error(&text, "\0", "invalid raw YAML character");
    }
}

fn assert_embedded_yaml_error(text: &str, token: &str, message: &str) {
    let Err(errors) = reqif_md::load(source("design.md", text)) else {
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

#[test]
fn extracts_document_and_direct_fences_with_markdown_provenance() {
    let text = r#"# Requirements

```{reqif-yaml}
reqif:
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
```

```rust
fn ignored() {}
```

```{reqif-spec}
id: REQ
type: TYPE
values:
  text: Markdown requirement
```
"#;
    let resource = reqif_md::load(source("requirements.md", text)).unwrap();
    assert_eq!(resource.authoring.declarations.len(), 4);
    let store = Store::join(vec![resource]).unwrap();
    let object = store.node(store.find("REQ").unwrap()).unwrap();
    let alternative = object
        .children()
        .iter()
        .find(|child| child.role == R::AlternativeId)
        .unwrap();
    assert_eq!(
        store.node(alternative.node).unwrap().string(A::Identifier),
        Some("reqif-source:requirements.md#L22:C1")
    );
}

#[test]
fn custom_declaration_fence_uses_registered_profile() {
    let text = r#"```{reqif-yaml}
reqif:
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
  declarations:
    custom:
      macros: [myspec]
      type: TYPE
```

```{reqif-declaration:myspec}
id: REQ
long_name: Profile requirement
text: Authored in Markdown
```
"#;
    let store = Store::join(vec![reqif_md::load(source("profile.md", text)).unwrap()]).unwrap();
    let object = store.node(store.find("REQ").unwrap()).unwrap();
    assert_eq!(object.string(A::LongName), Some("Profile requirement"));
    let alternative = object
        .children()
        .iter()
        .find(|child| child.role == R::AlternativeId)
        .unwrap();
    assert_eq!(
        store.node(alternative.node).unwrap().string(A::Identifier),
        Some("reqif-source:profile.md#L20:C1")
    );
}

#[test]
fn annotation_fence_builds_a_generic_candidate() {
    let text = r#"```{reqif-annotation:implements}
item: architecture
target: [REQ-1, REQ-2]
```
"#;
    let resource = reqif_md::load(source("design.md", text)).unwrap();
    let declaration = &resource.authoring.declarations[0];
    assert_eq!(declaration.family, "annotation-use");
    assert!(matches!(
        &field(&declaration.value, "path").kind,
        AuthoringValueKind::Scalar(Value::String(value)) if value.as_ref() == "implements"
    ));
    assert!(matches!(
        &field(&declaration.value, "locator").kind,
        AuthoringValueKind::Scalar(Value::String(value)) if value.as_ref() == "reqif-source:design.md#L2:C1"
    ));
}

#[test]
fn annotation_fence_uses_profile_and_keeps_source_locator() {
    let text = r#"```{reqif-yaml}
reqif:
  spec-object-type:
    - id: REQUIREMENT
    - id: EVIDENCE
  spec-relation-type:
    - id: IMPLEMENTS
  spec-object:
    - id: REQ-1
      type: REQUIREMENT
  annotations:
    implementation:
      macros: [implements]
      type: EVIDENCE
      relation_type: IMPLEMENTS
      id_prefix: EV
```

```{reqif-annotation:implements}
item: architecture
target: REQ-1
```
"#;
    let store = Store::join(vec![reqif_md::load(source("design.md", text)).unwrap()]).unwrap();
    let evidence = store.node(store.find("EV-ARCHITECTURE").unwrap()).unwrap();
    let alternative = evidence
        .children()
        .iter()
        .find(|child| child.role == R::AlternativeId)
        .unwrap();
    assert_eq!(
        store.node(alternative.node).unwrap().string(A::Identifier),
        Some("reqif-source:design.md#L20:C1")
    );
}

#[test]
fn marker_free_markdown_is_empty_and_bad_fences_fail() {
    let resource = reqif_md::load(source("notes.md", "# Notes\n\nOrdinary prose.\n")).unwrap();
    assert!(resource.authoring.declarations.is_empty());

    let nested = "> ```{reqif-spec}\n> id: REQ\n> ```\n";
    let mut errors = match reqif_md::load(source("nested.md", nested)) {
        Ok(_) => panic!("nested fence unexpectedly loaded"),
        Err(errors) => errors,
    };
    let error = errors.remove(0);
    assert!(error.message.contains("beginning of a line") || error.message.contains("nested"));

    let unterminated = "```{reqif-spec}\nid: REQ\n";
    let mut errors = match reqif_md::load(source("bad.md", unterminated)) {
        Ok(_) => panic!("unterminated fence unexpectedly loaded"),
        Err(errors) => errors,
    };
    let error = errors.remove(0);
    assert!(error.message.contains("unterminated"));
}

#[test]
fn fence_markers_followed_by_non_space_whitespace_do_not_close_a_block() {
    let prefix = "# Café\n\n";
    for suffix in ["\u{a0}", "\t"] {
        let text = format!("{prefix}```{{reqif-spec}}\nid: REQ\ntype: TYPE\n```{suffix}");
        let Err(errors) = reqif_md::load(source("unclosed.md", &text)) else {
            panic!("fence with trailing {suffix:?} unexpectedly loaded");
        };
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].message, "unterminated ReqIF Markdown fence");
        let location = errors[0].location.as_ref().unwrap();
        assert_eq!(location.path, std::path::Path::new("unclosed.md"));
        assert_eq!(location.span, Some(prefix.len()..text.len()));
    }
}

#[test]
fn explicit_closers_preserve_declarations_and_spans_across_sections() {
    let text = "# Café\r\n\r\n\
        ```{reqif-spec}\r\n\
        id: FIRST\r\n\
        type: TYPE\r\n\
        \x20  ````  \r\n\r\n\
        ## Next section\n\n\
        ~~~{reqif-spec}\n\
        id: SECOND\n\
        type: TYPE\n\
        ~~~";
    let resource = reqif_md::load(source("sections.md", text)).unwrap();
    let declarations = &resource.authoring.declarations;
    assert_eq!(declarations.len(), 2);
    for (declaration, id) in declarations.iter().zip(["FIRST", "SECOND"]) {
        assert_eq!(declaration.family, "spec-object");
        let start = text.find(id).unwrap();
        assert_eq!(
            field(&declaration.value, "id").span,
            start..start + id.len()
        );
        assert_eq!(declaration.value.span.start, start - "id: ".len());
    }
}

#[test]
fn empty_annotation_targets_report_an_error_instead_of_panicking() {
    let text = r#"```{reqif-yaml}
reqif:
  spec-object-type:
    - id: EVIDENCE
  spec-relation-type:
    - id: TRACE
  annotations:
    implementation:
      macros: [implements]
      type: EVIDENCE
      relation_type: TRACE
```

```{reqif-annotation:implements}
item: architecture
target: []
```
"#;
    let resource = reqif_md::load(source("empty-target.md", text)).unwrap();
    let errors = match Store::join(vec![resource]) {
        Ok(_) => panic!("empty annotation target unexpectedly joined"),
        Err(errors) => errors,
    };
    assert!(errors[0].message.contains("cannot be empty"));
}

#[test]
fn markdown_annotation_errors_point_to_the_target_entry() {
    let definitions = r#"```{reqif-yaml}
reqif:
  spec-object-type:
    - id: REQUIREMENT
    - id: EVIDENCE
  spec-relation-type:
    - id: TRACE
  spec-object:
    - id: REQ
      type: REQUIREMENT
  annotations:
    implementation:
      macros: [implements]
      type: EVIDENCE
      relation_type: TRACE
```

```{reqif-annotation:implements}
item: architecture
"#;
    for (targets, token, message) in [
        (
            "[REQ, MISSING]",
            "MISSING",
            "must name a declared SpecObject",
        ),
        ("[REQ, 'REQ']", "'REQ'", "duplicate annotation target"),
    ] {
        let text = format!("{definitions}target: {targets}\n```\n");
        let resource = reqif_md::load(source("design.md", &text)).unwrap();
        let Err(errors) = Store::join(vec![resource]) else {
            panic!("expected an annotation error for {targets}");
        };
        assert_eq!(errors.len(), 1);
        let error = &errors[0];
        assert!(error.message.contains(message), "{error}");
        let location = error.location.as_ref().unwrap();
        let start = text.find(token).unwrap();
        assert_eq!(location.path, std::path::Path::new("design.md"));
        assert_eq!(location.span, Some(start..start + token.len()), "{error}");
    }
}
