use reqif_core::{
    authoring::{
        AuthoringValue, AuthoringValueKind, SourceHierarchy, SourceResource, SourceResourceKind,
    },
    events::Value,
    model::kinds::{ReqIfAssociationKind as R, ReqIfAttributeKind as A, ReqIfNodeKind as K},
    source::LoadedSource,
    store::Store,
};

const TYPES: &str = r#"
[reqif]
datatype = [{id = 'DT', kind = 'string'}, {id = 'DT-INT', kind = 'integer'}]
attribute-definition = [
 {id = 'TEXT', key = 'text', datatype = 'DT'},
 {id = 'EVIDENCE', key = 'evidence', datatype = 'DT'},
 {id = 'CONTENT', key = 'content', datatype = 'DT'},
 {id = 'VERSION', key = 'version', datatype = 'DT-INT'}
]
spec-object-type = [
 {id = 'REQ', attributes = ['TEXT']},
 {id = 'CODE', attributes = ['EVIDENCE']},
 {id = 'TOOL-REQ', attributes = ['CONTENT', 'VERSION']}
]
spec-relation-type = [{id = 'TRACE'}]
[reqif.declarations.tool-requirement]
macros = ['tool_req', 'project::tool_req']
type = 'TOOL-REQ'
[reqif.declarations.tool-requirement.links]
fully_verifies = 'TRACE'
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
        "reqif-rust:A"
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
fn multiline_inline_values_lower_equivalently_from_toml_and_rustdoc() {
    let body = r#"id = "A"
type = "TOOL-REQ"
values = {
    content = "Café \u263A", # TOML escapes still apply
    version = 0x2a,
}
"#;
    let toml = format!("[[reqif.spec-object]]\n{body}");
    let rust = format!("#[doc = r#\"```reqif-spec\n{body}```\n\"#]\nstruct A;\n");
    let standalone = reqif_toml::load(source("requirement.toml", &toml))
        .expect("standalone TOML accepts multiline inline tables with trailing commas");
    let documented = reqif_rust::load(source("requirement.rs", &rust))
        .expect("Rustdoc accepts the same TOML values as standalone TOML");

    for (resource, path, text) in [
        (standalone, "requirement.toml", &toml),
        (documented, "requirement.rs", &rust),
    ] {
        let store = Store::join(vec![
            reqif_toml::load(source("types.toml", TYPES)).unwrap(),
            resource,
        ])
        .unwrap();
        let object = store.node(store.find("A").unwrap()).unwrap();
        assert_eq!(object.reference(R::Type), store.find("TOOL-REQ"), "{path}");
        for (kind, definition, expected, token) in [
            (
                K::AttributeValueString,
                "CONTENT",
                Value::String("Café ☺".into()),
                r#""Café \u263A""#,
            ),
            (
                K::AttributeValueInteger,
                "VERSION",
                Value::Integer(42),
                "0x2a",
            ),
        ] {
            let (id, value) = store.of_kind(kind).next().unwrap();
            assert_eq!(value.parent(), store.find("A"), "{path}");
            assert!(object.children().iter().any(|child| child.node == id));
            assert_eq!(
                value.reference(R::Definition),
                store.find(definition),
                "{path}"
            );
            let attribute = value
                .attributes()
                .iter()
                .find(|a| a.kind == A::TheValue)
                .unwrap();
            assert_eq!(attribute.value, expected, "{path}");
            assert_eq!(attribute.location.path, std::path::Path::new(path));
            assert_eq!(
                &text[attribute.location.span.clone().unwrap()],
                token,
                "{path}"
            );
        }
    }
}

#[test]
fn documentation_fence_preserves_inline_backticks_and_source_spans() {
    let text = concat!(
        "/// ```reqif-spec\r\n",
        "/// id = \"A\"\r\n",
        "/// type = \"REQ\"\r\n",
        "/// values = { text = \"Café shall display ``` verbatim.\" }\r\n",
        "/// ```\r\n",
        "struct A;\r\n",
    );
    let resource = reqif_rust::load(source("backticks.rs", text)).unwrap();
    assert_eq!(resource.authoring.declarations.len(), 1);
    let declaration = &resource.authoring.declarations[0].value;
    let opener = text.find("```reqif-spec").unwrap();
    assert_eq!(declaration.span, opener..opener);
    let value = field(field(declaration, "values"), "text");
    assert_eq!(string(value), "Café shall display ``` verbatim.");
    assert_eq!(
        &text[value.span.clone()],
        "\"Café shall display ``` verbatim.\""
    );
}

#[test]
fn documentation_fences_ignore_prose_and_other_code_blocks() {
    let text = r#"
/// To document a requirement, write ```reqif-spec
///
/// ````markdown
/// An example with inline ``` backticks.
/// ```reqif-spec
/// this is only an example
/// ```
/// ````
///
/// ```markdown
/// Another example with inline ``` backticks.
/// ```reqif-spec
/// this is also only an example
/// ```
///
/// ```reqif-spec
/// id = "A"
/// type = "REQ"
/// ```
struct A;
"#;
    let resource = reqif_rust::load(source("examples.rs", text)).unwrap();
    assert_eq!(resource.authoring.declarations.len(), 1);
    let declaration = &resource.authoring.declarations[0].value;
    assert_eq!(string(field(declaration, "id")), "A");
    let opener = text.rfind("```reqif-spec").unwrap();
    assert_eq!(declaration.span, opener..opener);
}

#[test]
fn documentation_fence_locator_uses_the_opener_line_in_a_block_comment() {
    let text = r#"
/** In prose, ```reqif-spec is an example.

```reqif-spec
id = "A"
type = "REQ"
```
*/
struct A;
"#;
    let resource = reqif_rust::load(source("block.rs", text)).unwrap();
    assert_eq!(resource.authoring.declarations.len(), 1);
    let declaration = &resource.authoring.declarations[0].value;
    let opener = text.rfind("```reqif-spec").unwrap();
    assert_eq!(declaration.span, opener..opener);
}

#[test]
fn escaped_doc_attributes_map_opener_and_join_diagnostics_to_source_bytes() {
    let text = concat!(
        r##"#[doc = "Example \u{1F642}: ```reqif-spec\n\n\x60``reqif-spec\nid = \"A\"\ntype = \"M\u{49}SS"##,
        "\\\r\n \t",
        r##"ING\"\n```"]"##,
        "\r\nstruct A;\r\n",
    );
    let resource = reqif_rust::load(source("escaped.rs", text)).unwrap();
    assert_eq!(resource.authoring.declarations.len(), 1);
    let declaration = &resource.authoring.declarations[0].value;
    let opener = text.find(r"\x60``reqif-spec").unwrap();
    assert_eq!(declaration.span, opener..opener);

    let type_value = field(declaration, "type");
    let spelling = concat!(r#"\"M\u{49}SS"#, "\\\r\n \t", r#"ING\""#);
    let start = text.find(spelling).unwrap();
    let span = start..start + spelling.len();
    assert_eq!(string(type_value), "MISSING");
    assert_eq!(type_value.span, span);

    let diagnostics = Store::join(vec![
        resource,
        reqif_toml::load(source("types.toml", TYPES)).unwrap(),
    ])
    .err()
    .expect("an undefined type must fail join");
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.message.contains("\"MISSING\""))
        .expect("missing type diagnostic");
    let location = diagnostic.location.as_ref().unwrap();
    assert_eq!(location.path, std::path::Path::new("escaped.rs"));
    assert_eq!(location.span, Some(span));
}

#[test]
fn raw_doc_attributes_keep_literal_source_bytes() {
    let text = r###"#[doc = r#"Example: ```reqif-spec

```reqif-spec
id = "A"
type = "REQ"
values = { text = "Café \u263A" }
```
"#]
struct A;
"###;
    let resource = reqif_rust::load(source("raw.rs", text)).unwrap();
    let declaration = &resource.authoring.declarations[0].value;
    let opener = text.rfind("```reqif-spec").unwrap();
    assert_eq!(declaration.span, opener..opener);
    let value = field(field(declaration, "values"), "text");
    assert_eq!(string(value), "Café ☺");
    assert_eq!(&text[value.span.clone()], r#""Café \u263A""#);
}

#[test]
fn documentation_fences_declare_specifications_and_hierarchy() {
    let text = r#"
/// ```reqif-spec
/// id = "A"
/// type = "REQ"
/// values = { text = "A requirement" }
/// ```
fn requirement() {}

/// ```reqif-specification
/// id = "SPEC"
/// type = "SPEC-TYPE"
/// ```
fn specification() {}

/// ```reqif-hierarchy
/// id = "H-A-DOC"
/// parent = "SPEC"
/// object = "A"
/// is_table_internal = false
/// ```
fn hierarchy() {}

#[reqif_hierarchy(id = "H-A", parent = "SPEC", object = "A", is_table_internal = false)]
fn macro_hierarchy() {}
"#;
    let store = Store::join(vec![
        reqif_rust::load(source("src/lib.rs", text)).unwrap(),
        reqif_toml::load(source("types.toml", TYPES)).unwrap(),
        reqif_toml::load(source(
            "specification.toml",
            "[reqif]\nspecification-type = [{id = 'SPEC-TYPE'}]\n",
        ))
        .unwrap(),
    ])
    .unwrap();
    let hierarchy = store.node(store.find("H-A").unwrap()).unwrap();
    assert_eq!(hierarchy.parent(), store.find("SPEC"));
    assert_eq!(hierarchy.reference(R::Object), store.find("A"));
    assert_eq!(
        hierarchy.attribute(A::IsTableInternal),
        Some(&Value::Boolean(false))
    );
    assert_eq!(store.of_kind(K::SpecHierarchy).count(), 2);
}

#[test]
fn source_hierarchy_omits_unregistered_candidates_and_does_not_infer_external_modules() {
    let mut candidate = reqif_rust::load(source(
        "src/lib.rs",
        "#[unknown(value = 1)]\nmod external;\n",
    ))
    .unwrap();
    candidate.authoring.source = Some(SourceResource {
        package: "demo".into(),
        kind: SourceResourceKind::Rust,
        path: "src/lib.rs".into(),
    });
    candidate.authoring.source_hierarchy = Some(SourceHierarchy {
        name: "demo".into(),
    });
    assert!(candidate.authoring.modules.is_empty());

    let mut object = reqif_toml::load(source(
        "requirements.toml",
        "[reqif]\nspec-object = [{id = 'A', type = 'REQ'}]\n",
    ))
    .unwrap();
    object.authoring.source = Some(SourceResource {
        package: "demo".into(),
        kind: SourceResourceKind::Toml,
        path: "requirements.toml".into(),
    });
    let store = Store::join(vec![
        candidate,
        object,
        reqif_toml::load(source("types.toml", TYPES)).unwrap(),
    ])
    .unwrap();
    assert_eq!(store.sources().len(), 2);
    assert!(store.find("REQIF-SOURCE-SPECIFICATION-TYPE").is_some());
    assert!(
        store
            .of_kind(K::SpecObject)
            .all(|(_, node)| node.string(A::LongName) != Some("external"))
    );
}

#[test]
fn documentation_fence_errors_and_unsupported_sites_are_handled() {
    let unterminated = "/// ```reqif-spec\n/// id = \"A\"\n/// ``` trailing text\nstruct A;";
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
fn documentation_fence_toml_errors_point_to_original_tokens() {
    for (text, token) in [
        (
            concat!(
                "#[allow(dead_code)]\r\n",
                "/// ```reqif-spec\r\n",
                "/// id = \"A\" # Café\r\n",
                "/// values = @\r\n",
                "/// ```\r\n",
                "struct A;\r\n",
            ),
            "@",
        ),
        (
            concat!(
                "#[allow(dead_code)]\n",
                r#"#[doc = "Café\n```reqif-spec\nid = \"A\"\nvalues = \u{40}\n```"]"#,
                "\nstruct A;\n",
            ),
            r"\u{40}",
        ),
        (
            concat!(
                "#[allow(dead_code)]\n",
                r#"#[doc = "Café\n```reqif-spec\nid = \"A\"\nvalues = \u{1F642}\n```"]"#,
                "\nstruct A;\n",
            ),
            r"\u{1F642}",
        ),
    ] {
        let Err(errors) = reqif_rust::load(source("bad-toml.rs", text)) else {
            panic!("expected malformed fence TOML")
        };
        assert_eq!(errors.len(), 1);
        assert!(
            errors[0]
                .message
                .contains("invalid ReqIF documentation TOML")
        );
        let start = text.find(token).unwrap();
        let location = errors[0].location.as_ref().unwrap();
        assert_eq!(location.path, std::path::Path::new("bad-toml.rs"));
        assert_eq!(location.span, Some(start..start + token.len()));
    }
}

#[test]
fn documentation_fence_toml_eof_points_to_the_end_of_the_body() {
    let text = concat!(
        "/// ```reqif-spec\n",
        "/// id = \"A\"\n",
        "/// values = [\n",
        "/// ```\n",
        "struct A;\n",
    );
    let Err(errors) = reqif_rust::load(source("bad-toml.rs", text)) else {
        panic!("expected an unclosed TOML array")
    };
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0]
            .message
            .contains("invalid ReqIF documentation TOML")
    );
    let end = text.find("[\n").unwrap() + 1;
    assert_eq!(errors[0].location.as_ref().unwrap().span, Some(end..end));
}

#[test]
fn documentation_fence_shape_errors_point_to_the_field_table_or_opener() {
    for (body, token, message) in [
        ("/// id = false\n", "false", "requires an id string"),
        ("/// [values]\n", "[values]", "cannot contain TOML tables"),
        (
            "/// [[values]]\n",
            "[[values]]",
            "cannot contain TOML tables",
        ),
        (
            "/// values.text = \"Café\"\n",
            "values",
            "cannot contain TOML tables",
        ),
        (
            "/// type = \"REQ\"\n",
            "```reqif-spec",
            "requires an id string",
        ),
    ] {
        let text = format!("#[allow(dead_code)]\n/// ```reqif-spec\n{body}/// ```\nstruct A;");
        let Err(errors) = reqif_rust::load(source("bad-shape.rs", &text)) else {
            panic!("expected an invalid fence shape: {body:?}")
        };
        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains(message), "input: {body:?}");
        let start = text.find(token).unwrap();
        assert_eq!(
            errors[0].location.as_ref().unwrap().span,
            Some(start..start + token.len()),
            "input: {body:?}"
        );
    }
}

#[test]
fn documentation_fence_structure_errors_point_to_the_offending_opener() {
    for (trailing, message) in [
        ("/// ```\n", "more than one ReqIF documentation fence"),
        ("", "unterminated ReqIF documentation fence"),
    ] {
        let text = format!(
            "#[allow(dead_code)]\n/// ```reqif-spec\n/// id = \"A\"\n/// ```\n\
             ///   ```reqif-relation\n/// id = \"R\"\n{trailing}struct A;"
        );
        let Err(errors) = reqif_rust::load(source("bad-structure.rs", &text)) else {
            panic!("expected an invalid fence structure")
        };
        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains(message));
        let opener = "```reqif-relation";
        let start = text.find(opener).unwrap();
        assert_eq!(
            errors[0].location.as_ref().unwrap().span,
            Some(start..start + opener.len())
        );
    }
}

#[test]
fn rust_diagnostics_are_sorted_by_original_source_position() {
    let text = concat!(
        "#[reqif_hierarchy(id)]\n",
        "/// ```reqif-spec\n",
        "/// id = 42\n",
        "/// ```\n",
        "struct A;\n",
        "/// ```reqif-spec\n",
        "/// id = \"B\"\n",
        "/// values = @\n",
        "/// ```\n",
        "struct B;\n",
    );
    let Err(errors) = reqif_rust::load(source("ordered.rs", text)) else {
        panic!("expected malformed authoring data")
    };
    let spans: Vec<_> = errors
        .iter()
        .map(|error| error.location.as_ref().unwrap().span.clone().unwrap())
        .collect();
    assert_eq!(
        spans,
        ["id", "42", "@"].map(|token| {
            let start = text.find(token).unwrap();
            start..start + token.len()
        })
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
fn configured_declaration_attributes_generate_typed_objects() {
    let text = r#"
        #[tool_req(
            id = "tool_req__loader",
            long_name = "Resource loading",
            content = "The tool shall load requirement resources.",
            version = 1,
            fully_verifies = ["tool_req__target"],
        )]
        struct Loader;
        #[::project::tool_req(id = "tool_req__target", content = "Target", version = 1)]
        struct Target;
        #[unregistered(not = valid::syntax)] struct Ignored;
    "#;
    let store = Store::join(vec![
        reqif_rust::load(source("declarations.rs", text)).unwrap(),
        reqif_toml::load(source("types.toml", TYPES)).unwrap(),
    ])
    .unwrap();
    let object = store.node(store.find("tool_req__loader").unwrap()).unwrap();
    assert_eq!(object.reference(R::Type), store.find("TOOL-REQ"));
    assert_eq!(object.string(A::LongName), Some("Resource loading"));
    let values: Vec<_> = object
        .children()
        .iter()
        .map(|child| store.node(child.node).unwrap())
        .collect();
    assert!(values.iter().any(|value| {
        value.reference(R::Definition) == store.find("CONTENT")
            && value.string(A::TheValue) == Some("The tool shall load requirement resources.")
    }));
    assert!(values.iter().any(|value| {
        value.reference(R::Definition) == store.find("VERSION")
            && value.attribute(A::TheValue) == Some(&Value::Integer(1))
    }));
    let alternative = object
        .children()
        .iter()
        .find(|child| child.role == R::AlternativeId)
        .unwrap();
    assert_eq!(
        store.node(alternative.node).unwrap().string(A::Identifier),
        Some("reqif-rust:Loader")
    );
    let relation = store.of_kind(K::SpecRelation).next().unwrap().1;
    assert_eq!(
        relation.reference(R::Source),
        store.find("tool_req__loader")
    );
    assert_eq!(
        relation.reference(R::Target),
        store.find("tool_req__target")
    );
    assert_eq!(relation.reference(R::Type), store.find("TRACE"));
}

#[test]
fn selected_declaration_errors_are_deferred_until_join() {
    for (rust, expected) in [
        (
            "#[tool_req(content = \"missing id\", version = 1)] struct Missing;",
            "missing authoring field \"id\"",
        ),
        (
            "#[tool_req(id = \"bad\", unknown = true)] struct Unknown;",
            "unknown attribute key \"unknown\"",
        ),
        (
            "#[tool_req(id = \"bad\", fully_verifies = 1)] struct Link;",
            "requires string target IDs",
        ),
    ] {
        let resource = reqif_rust::load(source("bad-declaration.rs", rust)).unwrap();
        let Err(errors) = Store::join(vec![
            resource,
            reqif_toml::load(source("types.toml", TYPES)).unwrap(),
        ]) else {
            panic!("expected declaration error")
        };
        assert!(
            errors[0].message.contains(expected),
            "expected {expected:?}, got {:?}",
            errors[0].message
        );
    }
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
