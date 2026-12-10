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
