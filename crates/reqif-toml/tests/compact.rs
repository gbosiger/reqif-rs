use reqif_core::{
    authoring::AuthoringValueKind,
    events::Value,
    model::kinds::{ReqIfAssociationKind as R, ReqIfAttributeKind as A, ReqIfNodeKind as N},
    source::LoadedSource,
    store::{ResourceBuilder, Store},
};
use reqif_toml::{emit, emit_at, load};

fn source(path: &str, text: &str) -> LoadedSource {
    LoadedSource::new(path.into(), text.into())
}

const TYPES: &str = r#"
[[reqif.datatype]]
id = 'DT'
kind = 'string'
[[reqif.attribute-definition]]
id = 'AD'
key = 'title'
datatype = 'DT'
[[reqif.spec-object-type]]
id = 'TYPE'
attributes = ['AD']
"#;
const OBJECT: &str = r#"
[[reqif.spec-object]]
id = 'REQ'
type = 'TYPE'
[reqif.spec-object.values]
title = 'Hello'
"#;

#[test]
fn flat_document_resolves_ownership_relations_and_hierarchy() {
    let text = format!(
        r#"[reqif]
lang = 'en'
{TYPES}{OBJECT}
[[reqif.spec-object]]
id = 'REQ2'
type = 'TYPE'
[[reqif.spec-relation-type]]
id = 'REL-TYPE'
[[reqif.spec-relation]]
id = 'REL'
type = 'REL-TYPE'
source = 'REQ'
target = 'REQ2'
[[reqif.specification]]
id = 'SPEC'
children = ['REQ', 'REQ2']
[[reqif.specification-type]]
id = 'SPEC-TYPE'
[[reqif.specification]]
id = 'SPEC2'
type = 'SPEC-TYPE'
children = ['REQ2']
[[reqif.relation-group-type]]
id = 'GROUP-TYPE'
"#
    );
    let resource = load(source("flat.toml", &text)).unwrap();
    let store = Store::join(vec![resource]).unwrap();
    assert_eq!(
        store.node(store.find("AD").unwrap()).unwrap().parent(),
        store.find("TYPE")
    );
    assert_eq!(
        store
            .node(store.find("REL").unwrap())
            .unwrap()
            .reference(R::Target),
        store.find("REQ2")
    );
    assert_eq!(store.of_kind(N::SpecHierarchy).count(), 3);
    assert_eq!(
        store
            .node(store.find("DT").unwrap())
            .unwrap()
            .attribute(A::MaxLength),
        Some(&Value::Integer(i64::MAX))
    );
    assert_eq!(store.of_kind(N::Header).count(), 1);
    for (id, header) in [
        ("DT", "datatype"),
        ("AD", "attribute-definition"),
        ("TYPE", "spec-object-type"),
        ("REQ", "spec-object"),
        ("REL-TYPE", "spec-relation-type"),
        ("REL", "spec-relation"),
        ("SPEC", "specification"),
        ("SPEC-TYPE", "specification-type"),
        ("GROUP-TYPE", "relation-group-type"),
    ] {
        let node = store.node(store.find(id).unwrap()).unwrap();
        let alt = node
            .children()
            .iter()
            .find(|c| c.role == R::AlternativeId)
            .unwrap();
        let start = text.find(&format!("[[reqif.{header}]]")).unwrap();
        let expected =
            reqif_core::authoring::source_locator(&source("flat.toml", &text), start..start)
                .unwrap();
        assert_eq!(
            store.node(alt.node).unwrap().string(A::Identifier),
            Some(expected.as_str())
        );
    }
    assert_eq!(store.of_kind(N::AlternativeId).count(), 11);
}

#[test]
fn compact_hierarchy_accepts_recursive_standard_fields_and_flat_declarations() {
    let text = format!(
        r#"[reqif]
{TYPES}{OBJECT}
[[reqif.spec-object]]
id = 'REQ2'
type = 'TYPE'
[[reqif.specification]]
id = 'SPEC'
children = [{{id = 'H-ROOT', object = 'REQ', is_table_internal = false, editable_attributes = ['AD'], children = [{{object = 'REQ2'}}]}}]
"#
    );
    let flat = format!(
        "# {}\n[reqif]\n[[reqif.spec-hierarchy]]\nid = 'H-SIBLING'\nparent = 'SPEC'\nobject = 'REQ2'\nchildren = [{{id = 'H-INLINE', object = 'REQ'}}]\n[[reqif.spec-hierarchy]]\nid = 'H-FLAT-CHILD'\nparent = 'H-SIBLING'\nobject = 'REQ2'\n",
        "cross-resource provenance ".repeat(20)
    );
    let store = Store::join(vec![
        load(source("hierarchy.toml", &text)).unwrap(),
        load(source("flat-hierarchy.toml", &flat)).unwrap(),
    ])
    .unwrap();
    let root = store.node(store.find("H-ROOT").unwrap()).unwrap();
    assert_eq!(
        root.attribute(A::IsTableInternal),
        Some(&Value::Boolean(false))
    );
    assert_eq!(root.reference(R::Object), store.find("REQ"));
    let alternative = root
        .children()
        .iter()
        .find(|child| child.role == R::AlternativeId)
        .unwrap();
    assert!(
        store
            .node(alternative.node)
            .unwrap()
            .string(A::Identifier)
            .unwrap()
            .starts_with("reqif-source:hierarchy.toml#")
    );
    assert_eq!(
        root.references()
            .iter()
            .find(|reference| reference.role == R::EditableAttributes)
            .and_then(|reference| reference.resolved),
        store.find("AD")
    );
    assert_eq!(
        root.children()
            .iter()
            .filter(|child| child.role == R::Children)
            .count(),
        1
    );
    assert_eq!(
        store
            .node(store.find("H-SIBLING").unwrap())
            .unwrap()
            .parent(),
        store.find("SPEC")
    );
    assert_eq!(
        store
            .node(store.find("H-SIBLING").unwrap())
            .unwrap()
            .children()
            .iter()
            .filter(|child| child.role == R::Children)
            .count(),
        2
    );
    assert_eq!(
        store
            .node(store.find("H-SIBLING").unwrap())
            .unwrap()
            .location()
            .path
            .as_path(),
        std::path::Path::new("flat-hierarchy.toml")
    );
    assert_eq!(
        store
            .node(store.find("H-INLINE").unwrap())
            .unwrap()
            .location()
            .path
            .as_path(),
        std::path::Path::new("flat-hierarchy.toml")
    );
    assert_eq!(store.of_kind(N::SpecHierarchy).count(), 5);
}

#[test]
fn flat_hierarchy_containment_cycles_are_rejected_without_order_dependence() {
    let text = r#"[reqif]
specification = [{id = 'SPEC'}]
spec-hierarchy = [
  {id = 'H-A', parent = 'H-B', object = 'REQ'},
  {id = 'H-B', parent = 'H-A', object = 'REQ'},
]
"#;
    let Err(error) = Store::join(vec![load(source("cycle.toml", text)).unwrap()]) else {
        panic!("expected a hierarchy cycle error")
    };
    assert!(error[0].message.contains("hierarchy containment cycle"));
}

#[test]
fn flat_hierarchy_reports_missing_specification_ids_without_panicking() {
    let text = r#"[reqif]
specification = [{children = []}]
spec-hierarchy = [{id = 'H', parent = 'SPEC', object = 'REQ'}]
"#;
    let Err(error) = Store::join(vec![load(source("missing-id.toml", text)).unwrap()]) else {
        panic!("expected a missing identifier error")
    };
    assert!(error[0].message.contains("missing authoring field \"id\""));
}

#[test]
fn malformed_cross_resource_hierarchy_reports_its_own_source() {
    let specification = load(source(
        "specification.toml",
        "[reqif]\nspecification = [{id = 'SPEC'}]\n",
    ))
    .unwrap();
    let hierarchy = load(source(
        "hierarchy.toml",
        "[reqif]\nspec-hierarchy = [{id = 'H', parent = 'SPEC'}]\n",
    ))
    .unwrap();
    let Err(error) = Store::join(vec![specification, hierarchy]) else {
        panic!("expected a missing object error")
    };
    assert!(
        error[0]
            .message
            .contains("missing authoring field \"object\"")
    );
    assert_eq!(
        error[0].location.as_ref().unwrap().path.as_path(),
        std::path::Path::new("hierarchy.toml")
    );
}

#[test]
fn inline_locators_preserve_unicode_columns_and_explicit_ids() {
    let text = "[reqif]\ndatatype = [{id = 'DT', kind = 'string', long_name = '\u{e9}'}, {id = 'DT2', kind = 'string'}]\nspec-object-type = [{id = 'TYPE', alternative_id = 'manual'}]\n";
    let store = Store::join(vec![load(source("dir/a b#\u{e9}.toml", text)).unwrap()]).unwrap();
    for (id, expected) in [
        ("DT", "reqif-source:dir/a%20b%23%C3%A9.toml#L2:C13"),
        ("DT2", "reqif-source:dir/a%20b%23%C3%A9.toml#L2:C60"),
        ("TYPE", "manual"),
    ] {
        let node = store.node(store.find(id).unwrap()).unwrap();
        let alternatives: Vec<_> = node
            .children()
            .iter()
            .filter(|c| c.role == R::AlternativeId)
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
}

#[test]
fn definition_locator_keeps_its_resource_after_cross_resource_ownership() {
    let store = Store::join(vec![
        load(source("owner.toml", "[reqif]\nspec-object-type = [{id = 'TYPE', attributes = ['AD']}]\ndatatype = [{id = 'DT', kind = 'string'}]" )).unwrap(),
        load(source("definition.toml", "[[reqif.attribute-definition]]\nid = 'AD'\nkey = 'text'\ndatatype = 'DT'" )).unwrap(),
    ]).unwrap();
    let node = store.node(store.find("AD").unwrap()).unwrap();
    assert_eq!(node.parent(), store.find("TYPE"));
    let alt = node
        .children()
        .iter()
        .find(|c| c.role == R::AlternativeId)
        .unwrap();
    assert_eq!(
        store.node(alt.node).unwrap().string(A::Identifier),
        Some("reqif-source:definition.toml#L1:C1")
    );
}

#[test]
fn cross_file_definition_and_literal_provenance_survive_join() {
    let store = Store::join(vec![
        load(source("objects.toml", OBJECT)).unwrap(),
        load(source("types.toml", TYPES)).unwrap(),
    ])
    .unwrap();
    let definition = store.node(store.find("AD").unwrap()).unwrap();
    assert_eq!(definition.location().path.to_str(), Some("types.toml"));
    assert!(
        TYPES[definition.location().span.clone().unwrap()]
            .starts_with("[[reqif.attribute-definition]]")
    );
    let (_, value) = store.of_kind(N::AttributeValueString).next().unwrap();
    let attr = value
        .attributes()
        .iter()
        .find(|a| a.kind == A::TheValue)
        .unwrap();
    assert_eq!(attr.location.path.to_str(), Some("objects.toml"));
    assert_eq!(&OBJECT[attr.location.span.clone().unwrap()], "'Hello'");
    assert_eq!(value.reference(R::Definition), store.find("AD"));
}

#[test]
fn aliases_infer_native_value_types() {
    for (kind, literal, expected) in [
        ("string", "'Hello'", N::AttributeValueString),
        ("integer", "42", N::AttributeValueInteger),
        ("boolean", "true", N::AttributeValueBoolean),
        ("real", "1.25", N::AttributeValueReal),
        ("date", "'2026-07-31T12:00:00Z'", N::AttributeValueDate),
        ("date", "2026-07-31T12:00:00Z", N::AttributeValueDate),
    ] {
        let text = format!(
            "{}{}",
            TYPES.replace("'string'", &format!("'{kind}'")),
            OBJECT.replace("'Hello'", literal)
        );
        let store = Store::join(vec![load(source("native.toml", &text)).unwrap()]).unwrap();
        assert_eq!(store.of_kind(expected).count(), 1, "{kind}");
    }
}

const ENUMERATION: &str = r#"
[[reqif.datatype]]
id = 'DT-STATUS'
kind = 'enumeration'
specified_values = [
  {id = 'ENUM-DRAFT', key = 1, other_content = '', long_name = 'Draft'},
  {id = 'ENUM-DONE', key = 2, other_content = '', long_name = 'Done'},
]
[[reqif.attribute-definition]]
id = 'AD-STATUS'
key = 'status'
datatype = 'DT-STATUS'
multi_valued = true
[[reqif.spec-object-type]]
id = 'TYPE'
attributes = ['AD-STATUS']
[[reqif.spec-object]]
id = 'REQ'
type = 'TYPE'
[reqif.spec-object.values]
status = ['ENUM-DRAFT', 'ENUM-DONE']
"#;

#[test]
fn enumeration_literals_and_selections_are_resolved() {
    let store = Store::join(vec![load(source("enumeration.toml", ENUMERATION)).unwrap()]).unwrap();
    assert_eq!(store.of_kind(N::DatatypeDefinitionEnumeration).count(), 1);
    assert_eq!(store.of_kind(N::AttributeDefinitionEnumeration).count(), 1);
    assert_eq!(store.of_kind(N::EnumValue).count(), 2);
    assert_eq!(store.of_kind(N::EmbeddedValue).count(), 2);

    let datatype = store.find("DT-STATUS").unwrap();
    for (id, key) in [("ENUM-DRAFT", 1), ("ENUM-DONE", 2)] {
        let literal = store.node(store.find(id).unwrap()).unwrap();
        assert_eq!(literal.parent(), Some(datatype));
        let properties = store
            .node(
                literal
                    .children()
                    .iter()
                    .find(|child| child.role == R::Properties)
                    .unwrap()
                    .node,
            )
            .unwrap();
        assert_eq!(properties.attribute(A::Key), Some(&Value::Integer(key)));
        assert_eq!(properties.string(A::OtherContent), Some(""));
        assert!(
            literal
                .children()
                .iter()
                .any(|child| child.role == R::AlternativeId)
        );
    }

    let (_, value) = store.of_kind(N::AttributeValueEnumeration).next().unwrap();
    assert_eq!(value.reference(R::Definition), store.find("AD-STATUS"));
    assert_eq!(
        value
            .references()
            .iter()
            .filter(|reference| reference.role == R::Values)
            .map(|reference| reference.resolved)
            .collect::<Vec<_>>(),
        vec![store.find("ENUM-DRAFT"), store.find("ENUM-DONE")]
    );
}

#[test]
fn enumeration_constraints_are_validated() {
    for (text, message) in [
        (
            ENUMERATION.replace("multi_valued = true", "multi_valued = false"),
            "single-valued enumeration",
        ),
        (
            ENUMERATION.replace(
                "['ENUM-DRAFT', 'ENUM-DONE']",
                "['ENUM-DRAFT', 'ENUM-DRAFT']",
            ),
            "duplicate enumeration value",
        ),
        (
            ENUMERATION.replace("{id = 'ENUM-DONE', key = 2", "{id = 'ENUM-DONE', key = 1"),
            "duplicate enumeration key",
        ),
        (
            ENUMERATION.replace(
                ", other_content = '', long_name = 'Draft'",
                ", long_name = 'Draft'",
            ),
            "missing authoring field \"other_content\"",
        ),
        (
            ENUMERATION.replace("multi_valued = true\n", ""),
            "MultiValued",
        ),
    ] {
        let errors = Store::join(vec![load(source("invalid-enum.toml", &text)).unwrap()])
            .err()
            .expect("invalid enumeration accepted");
        assert!(
            errors.iter().any(|error| error.message.contains(message)),
            "{errors:?}"
        );
    }

    let wrong_datatype = ENUMERATION.replace(
        "[[reqif.attribute-definition]]",
        "[[reqif.datatype]]\nid = 'DT-OTHER'\nkind = 'enumeration'\nspecified_values = [{id = 'ENUM-OTHER', key = 3, other_content = ''}]\n[[reqif.attribute-definition]]",
    ).replace(
        "['ENUM-DRAFT', 'ENUM-DONE']",
        "['ENUM-OTHER']",
    );
    let errors = Store::join(vec![
        load(source("wrong-enum.toml", &wrong_datatype)).unwrap(),
    ])
    .err()
    .expect("foreign enumeration literal accepted");
    assert!(errors.iter().any(|error| {
        error
            .message
            .contains("does not belong to the definition's datatype")
    }));
}

#[test]
fn defaults_and_annotation_configuration_are_generic_tables() {
    let text = format!(
        r#"
[reqif.defaults]
identifier = 'CUSTOM-DOC'
title = 'Compact document'
creation_time = 2026-07-31T12:00:00Z
last_change = '2026-07-31T12:00:00Z'
max_length = 80
[reqif.annotations.implements]
type = 'SOT-COVERAGE'
target = 'target'
evidence = 'evidence'
[reqif.annotations.implements.values]
kind = 'implementation'
{TYPES}{OBJECT}
[[reqif.attribute-definition]]
id = 'C-TARGET'
key = 'target'
datatype = 'DT'
[[reqif.attribute-definition]]
id = 'C-EVIDENCE'
key = 'evidence'
datatype = 'DT'
[[reqif.attribute-definition]]
id = 'C-KIND'
key = 'kind'
datatype = 'DT'
[[reqif.spec-object-type]]
id = 'SOT-COVERAGE'
attributes = ['C-TARGET', 'C-EVIDENCE', 'C-KIND']
"#
    );
    let resource = load(source("config.toml", &text)).unwrap();
    assert!(matches!(
        resource.authoring.declarations[0].value.kind,
        AuthoringValueKind::Table(_)
    ));
    let store = Store::join(vec![resource]).unwrap();
    let (_, header) = store.of_kind(N::Header).next().unwrap();
    assert_eq!(header.string(A::Identifier), Some("CUSTOM-DOC"));
    assert_eq!(header.string(A::Title), Some("Compact document"));
    assert_eq!(
        store
            .node(store.find("DT").unwrap())
            .unwrap()
            .attribute(A::MaxLength),
        Some(&Value::Integer(80))
    );
}

#[test]
fn semantic_errors_are_deferred_with_original_spans() {
    for (text, message, needle) in [
        (
            format!("{TYPES}{}", OBJECT.replace("title =", "typo =")),
            "unknown attribute key",
            "'Hello'",
        ),
        (
            format!("{TYPES}{}", OBJECT.replace("type = 'TYPE'", "")),
            "type",
            "[[reqif.spec-object]]",
        ),
        (
            format!("{TYPES}{}", OBJECT.replace("'Hello'", "42")),
            "String",
            "42",
        ),
        (
            format!("{TYPES}{OBJECT}\nunknown = true"),
            "unknown attribute key",
            "true",
        ),
        (
            TYPES.replace("key = 'title'", "key = 'title'\ntypo = true"),
            "unknown authoring field",
            "true",
        ),
    ] {
        let resource = load(source("invalid.toml", &text)).unwrap();
        let errors = Store::join(vec![resource])
            .err()
            .expect("invalid compact accepted");
        assert!(
            errors.iter().any(|e| e.message.contains(message)),
            "{errors:?}"
        );
        let location = errors[0].location.as_ref().unwrap();
        assert_eq!(location.path.to_str(), Some("invalid.toml"));
        assert!(
            text[location.span.clone().unwrap()].contains(needle),
            "{errors:?}"
        );
    }
}

#[test]
fn unknown_alternative_id_fields_highlight_their_values() {
    for (path, text) in [
        (
            "datatype.toml",
            r#"[[reqif.datatype]]
id = 'DT'
kind = 'string'
alternative_id.typo = 'défaut'
"#,
        ),
        (
            "enumeration.toml",
            r#"[[reqif.datatype]]
id = 'DT'
kind = 'enumeration'
specified_values = [
    {id = 'LIT', key = 1, other_content = '', alternative_id = {identifier = 'manual', typo = 'défaut'}},
]
"#,
        ),
        (
            "hierarchy.toml",
            r#"[reqif]
spec-object-type = [{id = 'TYPE'}]
spec-object = [{id = 'REQ', type = 'TYPE'}]
specification = [{id = 'SPEC', children = [{object = 'REQ', alternative_id = {typo = 'défaut'}}]}]
"#,
        ),
    ] {
        let resource = load(source(path, text)).unwrap();
        let Err(errors) = Store::join(vec![resource]) else {
            panic!("expected an unknown alternative_id field error in {path}");
        };
        assert!(errors[0].message.contains("unknown alternative_id field"));
        let location = errors[0].location.as_ref().unwrap();
        assert_eq!(location.path.as_path(), std::path::Path::new(path));
        assert_eq!(&text[location.span.clone().unwrap()], "'défaut'", "{path}");
    }
}

#[test]
fn compact_emit_is_explicitly_unresolved_and_offsets_errors_once() {
    let input = source("embedded.rs", TYPES);
    let mut sink = ResourceBuilder::new(input.clone());
    let error = emit(&input, &mut sink).unwrap_err().remove(0);
    assert!(error.message.contains("requires load and Store::join"));
    let mut sink = ResourceBuilder::new(input.clone());
    let shifted = emit_at(&input, 100, &mut sink).unwrap_err().remove(0);
    let span = error.location.unwrap().span.unwrap();
    assert_eq!(
        shifted.location.unwrap().span.unwrap(),
        span.start + 100..span.end + 100
    );
}

#[test]
fn family_shapes_and_non_root_keys_are_not_silently_ignored() {
    for text in [
        "[reqif.datatype]\nid = 'DT'\nkind = 'string'",
        "[[reqif.defaults]]\ntitle = 'wrong'",
        "[[reqif.annotations]]\n",
        "[reqif]\ndatatype = [42]",
        "[reqif.header]\ndatatype = []",
        "[reqif]\nunknown = []",
    ] {
        assert!(load(source("shape.toml", text)).is_err(), "{text}");
    }
}

#[test]
fn invalid_compact_declaration_array_member_highlights_its_value() {
    let text = "# é\n[reqif]\ndatatype = [{kind = 'string', id = 'DT'}, 9]\n";
    let Err(errors) = load(source("shape.toml", text)) else {
        panic!("expected a non-table compact declaration error");
    };
    let location = errors[0].location.as_ref().unwrap();
    assert_eq!(location.path.as_path(), std::path::Path::new("shape.toml"));
    assert_eq!(&text[location.span.clone().unwrap()], "9");
}

#[test]
fn inline_tables_and_arrays_preserve_native_spans() {
    let text = "[reqif]\ndatatype = [{ id = 'DT', kind = 'string' }]\nspec-object-type = [{ id = 'TYPE', attributes = ['AD'] }]\nattribute-definition = [{id = 'AD', key = 'title', datatype = 'DT'}]\nspec-object = [{id = 'REQ', type = 'TYPE', values = {title = 'Hello'}}]";
    let store = Store::join(vec![load(source("inline.toml", text)).unwrap()]).unwrap();
    assert_eq!(store.of_kind(N::AttributeValueString).count(), 1);
}

#[test]
fn compact_and_legacy_tables_share_one_unchanged_source() {
    let prefix = '\u{e9}';
    let text = format!(
        r#"# UTF-8 span prefix: {prefix}
[reqif]
lang = 'en'
[reqif.header]
identifier = 'LEGACY-DOC'
creation_time = '2026-07-31T12:00:00Z'
reqif_tool_id = 'reqif-toml'
reqif_version = '1.2'
source_tool_id = 'tests'
title = 'Mixed document'
[[reqif.content.spec_objects]]
identifier = 'LEGACY-REQ'
last_change = '2026-07-31T12:00:00Z'
type = 'TYPE'
[[reqif.content.spec_objects.values.string]]
definition = 'AD'
value = 'Legacy'
{TYPES}{OBJECT}"#
    );
    let store = Store::join(vec![load(source("mixed.toml", &text)).unwrap()]).unwrap();
    assert_eq!(store.of_kind(N::Header).count(), 1);
    assert_eq!(store.of_kind(N::SpecObject).count(), 2);
    let (_, header) = store.of_kind(N::Header).next().unwrap();
    assert_eq!(header.string(A::Identifier), Some("LEGACY-DOC"));
    let (_, root) = store.of_kind(N::Root).next().unwrap();
    assert_eq!(root.string(A::Lang), Some("en"));
    for (_, value) in store.of_kind(N::AttributeValueString) {
        let attr = value
            .attributes()
            .iter()
            .find(|a| a.kind == A::TheValue)
            .unwrap();
        assert_eq!(
            &text[attr.location.span.clone().unwrap()],
            format!("'{}'", attr.value.as_str().unwrap())
        );
    }
}

#[test]
fn definition_ownership_errors_are_left_to_core() {
    for text in [
        TYPES.replace("attributes = ['AD']", "attributes = []"),
        format!("{TYPES}\n[[reqif.spec-object-type]]\nid = 'OTHER'\nattributes = ['AD']"),
        TYPES.replace("attributes = ['AD']", "attributes = ['MISSING']"),
    ] {
        let resource = load(source("owners.toml", &text)).unwrap();
        assert!(Store::join(vec![resource]).is_err());
    }
}
