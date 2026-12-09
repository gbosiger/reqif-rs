use reqif_core::{
    events::{Event, EventSink, NodeClass, OffsetSink, Value},
    loader::ResourceLoader,
    model::kinds::{ReqIfAssociationKind as R, ReqIfAttributeKind as A, ReqIfNodeKind as N},
    source::LoadedSource,
    store::{Diagnostic, ResourceBuilder, ResourceStore, Store},
};
use reqif_toml::{TomlLoader, emit, emit_at, load};
use std::{ops::Range, path::Path};

const HEADER: &str = r#"[reqif]
lang = "en"
[reqif.header]
identifier = "DOC"
creation_time = "2026-07-31T12:00:00Z"
reqif_tool_id = "reqif-toml"
reqif_version = "1.2"
source_tool_id = "tests"
title = "Test document"
"#;

const TYPES: &str = r#"[[reqif.content.spec_types.spec_object_types]]
identifier = "TYPE"
last_change = "2026-07-31T12:00:00Z"
long_name = "Requirement"
description = "Type description"
[[reqif.content.spec_types.spec_object_types.attributes]]
identifier = "ATTR"
last_change = "2026-07-31T12:00:00Z"
long_name = "Title"
description = "Attribute description"
datatype = "DT"
is_editable = false

[[reqif.content.datatypes.string]]
identifier = "DT"
last_change = "2026-07-31T12:00:00Z"
long_name = "Short text"
description = "Datatype description"
max_length = 5
"#;

const OBJECTS: &str = r#"[[reqif.content.spec_objects]]
identifier = "REQ"
last_change = "2026-07-31T12:00:00Z"
long_name = "First requirement"
description = "Object description"
type = "TYPE"
[[reqif.content.spec_objects.values.string]]
definition = "ATTR"
value = "Hello"
"#;

fn source(path: &str, text: &str) -> LoadedSource {
    LoadedSource::new(path.into(), text.into())
}

fn fragment(path: &str, text: &str) -> ResourceStore {
    load(source(path, text)).unwrap()
}

fn errors(text: &str) -> Vec<Diagnostic> {
    load(source("invalid.toml", text))
        .err()
        .expect("invalid TOML accepted")
}

#[derive(Debug)]
struct RecordedNode {
    class: NodeClass,
    role: Option<R>,
    parent: Option<usize>,
    span: Range<usize>,
    attributes: Vec<(A, Value<'static>, Range<usize>)>,
    references: Vec<(R, String, Range<usize>)>,
}

#[derive(Default)]
struct OwnedRecording {
    nodes: Vec<RecordedNode>,
    stack: Vec<usize>,
}

impl EventSink for OwnedRecording {
    fn emit(&mut self, event: Event<'_>, span: Range<usize>) -> Result<(), Diagnostic> {
        match event {
            Event::BeginNode { class, role } => {
                let index = self.nodes.len();
                self.nodes.push(RecordedNode {
                    class,
                    role,
                    parent: self.stack.last().copied(),
                    span,
                    attributes: Vec::new(),
                    references: Vec::new(),
                });
                self.stack.push(index);
            }
            Event::Attribute { kind, value } => self.nodes[*self.stack.last().unwrap()]
                .attributes
                .push((kind, value.into_owned(), span)),
            Event::Reference { role, identifier } => self.nodes[*self.stack.last().unwrap()]
                .references
                .push((role, identifier.into(), span)),
            Event::Payload { .. } => panic!("unexpected payload"),
            Event::EndNode => {
                self.stack.pop().unwrap();
            }
        }
        Ok(())
    }
}

impl OwnedRecording {
    fn find(&self, identifier: &str) -> (usize, &RecordedNode) {
        self.nodes
            .iter()
            .enumerate()
            .find(|(_, node)| {
                node.attributes.iter().any(|(kind, value, _)| {
                    *kind == A::Identifier && value.as_str() == Some(identifier)
                })
            })
            .unwrap()
    }
}

#[test]
fn loaded_legacy_nodes_receive_only_model_permitted_locators() {
    let text = format!(
        r#"{HEADER}{TYPES}{OBJECTS}
[reqif.content.spec_objects.alternative_id]
identifier = "explicit"
[[reqif.content.spec_types.spec_relation_types]]
identifier = "RT"
last_change = "2026-07-31T12:00:00Z"
[[reqif.content.spec_types.specification_types]]
identifier = "ST"
last_change = "2026-07-31T12:00:00Z"
[[reqif.content.spec_types.relation_group_types]]
identifier = "GT"
last_change = "2026-07-31T12:00:00Z"
[[reqif.content.spec_relations]]
identifier = "REL"
last_change = "2026-07-31T12:00:00Z"
type = "RT"
source = "REQ"
target = "REQ"
[[reqif.content.specifications]]
identifier = "SPEC"
last_change = "2026-07-31T12:00:00Z"
type = "ST"
[[reqif.content.specifications.hierarchy]]
identifier = "HIER"
last_change = "2026-07-31T12:00:00Z"
object = "REQ"
"#
    );
    let input = source("legacy a.toml", &text);
    let mut recording = OwnedRecording::default();
    emit(&input, &mut recording).unwrap();
    assert_eq!(
        recording
            .nodes
            .iter()
            .filter(|n| n.class == NodeClass::Concrete(N::AlternativeId.try_into().unwrap()))
            .count(),
        1
    );
    let mut offset_recording = OwnedRecording::default();
    emit_at(&input, 27, &mut offset_recording).unwrap();
    assert_eq!(
        offset_recording
            .nodes
            .iter()
            .filter(|n| n.class == NodeClass::Concrete(N::AlternativeId.try_into().unwrap()))
            .count(),
        1
    );
    let store = Store::join(vec![load(input.clone()).unwrap()]).unwrap();
    for recorded in &recording.nodes {
        let Some((_, identifier, _)) = recorded
            .attributes
            .iter()
            .find(|(a, _, _)| *a == A::Identifier)
        else {
            continue;
        };
        if recorded.class == NodeClass::Concrete(N::AlternativeId.try_into().unwrap()) {
            continue;
        }
        let node = store
            .node(store.find(identifier.as_str().unwrap()).unwrap())
            .unwrap();
        let alternatives: Vec<_> = node
            .children()
            .iter()
            .filter(|c| c.role == R::AlternativeId)
            .collect();
        if recorded.class.association(R::AlternativeId).is_none() {
            assert!(alternatives.is_empty());
            continue;
        }
        assert_eq!(alternatives.len(), 1);
        let expected = if identifier.as_str() == Some("REQ") {
            "explicit".into()
        } else {
            reqif_core::authoring::source_locator(&input, recorded.span.clone()).unwrap()
        };
        assert_eq!(
            store
                .node(alternatives[0].node)
                .unwrap()
                .string(A::Identifier),
            Some(expected.as_str())
        );
    }
    assert_eq!(store.of_kind(N::AlternativeId).count(), 10);
}

#[test]
fn recording_preserves_model_operations_and_byte_spans() {
    let text = format!("# \u{e9}\n{HEADER}{TYPES}{OBJECTS}");
    let mut recording = OwnedRecording::default();
    emit(&source("spans.toml", &text), &mut recording).unwrap();
    assert!(recording.stack.is_empty());
    assert_eq!(
        recording.nodes[0].class,
        NodeClass::Concrete(N::Root.try_into().unwrap())
    );
    assert_eq!(recording.nodes[0].role, None);
    for (identifier, needle) in [
        ("DOC", "[reqif.header]"),
        ("DT", "[[reqif.content.datatypes.string]]"),
        ("TYPE", "[[reqif.content.spec_types.spec_object_types]]"),
        (
            "ATTR",
            "[[reqif.content.spec_types.spec_object_types.attributes]]",
        ),
        ("REQ", "[[reqif.content.spec_objects]]"),
    ] {
        let (_, node) = recording.find(identifier);
        assert_eq!(node.span.start, text.find(needle).unwrap());
        assert!(text[node.span.clone()].starts_with(needle));
        let (_, _, span) = node
            .attributes
            .iter()
            .find(|(kind, _, _)| *kind == A::Identifier)
            .unwrap();
        assert_eq!(&text[span.clone()], format!("\"{identifier}\""));
    }
    let (owner, _) = recording.find("TYPE");
    let (_, definition) = recording.find("ATTR");
    assert_eq!(definition.class, NodeClass::UnresolvedAttributeDefinition);
    assert_eq!(definition.parent, Some(owner));
    assert_eq!(definition.role, Some(R::SpecAttributes));
    assert_eq!(definition.references[0].0, R::Type);
    assert_eq!(definition.references[0].1, "DT");
    assert_eq!(&text[definition.references[0].2.clone()], "\"DT\"");
    let value = recording
        .nodes
        .iter()
        .find(|node| node.class == NodeClass::Concrete(N::AttributeValueString.try_into().unwrap()))
        .unwrap();
    assert_eq!(value.parent, Some(recording.find("REQ").0));
    assert_eq!(value.references[0].0, R::Definition);
    assert_eq!(value.attributes[0].0, A::TheValue);
    assert_eq!(value.attributes[0].1.as_str(), Some("Hello"));
    assert_eq!(&text[value.attributes[0].2.clone()], "\"Hello\"");
}

#[test]
fn header_only_empty_and_repeated_sessions_are_balanced() {
    let mut recording = OwnedRecording::default();
    for text in [HEADER, "[reqif]\n", "reqif = {}"] {
        emit(&source("fragment.toml", text), &mut recording).unwrap();
        assert!(recording.stack.is_empty());
    }
    assert_eq!(
        recording
            .nodes
            .iter()
            .filter(|node| node.class == NodeClass::Concrete(N::Content.try_into().unwrap()))
            .count(),
        3
    );
    let loader: &dyn ResourceLoader = &TomlLoader;
    let resource = loader.load(source("header.toml", HEADER)).unwrap();
    assert_eq!(resource.source.path(), Path::new("header.toml"));
    assert_eq!(resource.source.buffer(), HEADER);
    let store = Store::join(vec![resource, fragment("empty.toml", "[reqif]\n")]).unwrap();
    assert_eq!(
        store.node(store.root()).unwrap().string(A::Lang),
        Some("en")
    );
    assert!(store.of_kind(N::SpecObject).next().is_none());
    let header = store.node(store.find("DOC").unwrap()).unwrap();
    assert_eq!(header.string(A::Title), Some("Test document"));
    assert_eq!(header.string(A::CreationTime), Some("2026-07-31T12:00:00Z"));
}

#[test]
fn cross_resource_forward_references_join_with_metadata_and_provenance() {
    let store = Store::join(vec![
        fragment("objects.toml", OBJECTS),
        fragment("types.toml", TYPES),
        fragment("header.toml", HEADER),
    ])
    .unwrap();
    assert_eq!(store.sources().len(), 3);
    let object = store.node(store.find("REQ").unwrap()).unwrap();
    assert_eq!(object.reference(R::Type), store.find("TYPE"));
    assert_eq!(object.string(A::LongName), Some("First requirement"));
    assert_eq!(object.string(A::Description), Some("Object description"));
    let definition = store.node(store.find("ATTR").unwrap()).unwrap();
    assert_eq!(definition.kind(), N::AttributeDefinitionString);
    assert_eq!(definition.reference(R::Type), store.find("DT"));
    assert_eq!(
        definition.attribute(A::IsEditable),
        Some(&Value::Boolean(false))
    );
    let datatype = store.node(store.find("DT").unwrap()).unwrap();
    assert_eq!(datatype.attribute(A::MaxLength), Some(&Value::Integer(5)));
    let (_, value) = store.of_kind(N::AttributeValueString).next().unwrap();
    assert_eq!(value.reference(R::Definition), store.find("ATTR"));
    assert_eq!(value.string(A::TheValue), Some("Hello"));
    assert_eq!(definition.location().path, Path::new("types.toml"));
    assert_eq!(value.location().path, Path::new("objects.toml"));
}

#[test]
fn nested_ownership_is_not_inferred_from_declaration_order() {
    let text = format!(
        r#"{TYPES}
[[reqif.content.spec_types.spec_object_types]]
identifier = "OTHER-TYPE"
[[reqif.content.spec_types.spec_object_types.attributes]]
datatype = "DT"
identifier = "OTHER-ATTR"
{OBJECTS}
[[reqif.content.spec_objects]]
type = "OTHER-TYPE"
identifier = "OTHER-REQ"
[[reqif.content.spec_objects.values.string]]
value = "Other"
definition = "OTHER-ATTR"
[[reqif.content.spec_objects]]
identifier = "EMPTY-REQ"
type = "TYPE"
"#
    );
    let mut recording = OwnedRecording::default();
    emit(&source("owners.toml", &text), &mut recording).unwrap();
    for (owner, child) in [("TYPE", "ATTR"), ("OTHER-TYPE", "OTHER-ATTR")] {
        assert_eq!(
            recording.find(child).1.parent,
            Some(recording.find(owner).0)
        );
    }
    let empty = recording.find("EMPTY-REQ").0;
    assert!(
        !recording
            .nodes
            .iter()
            .any(|node| node.parent == Some(empty))
    );
    let other = recording.find("OTHER-REQ").0;
    let value = recording
        .nodes
        .iter()
        .find(|node| node.parent == Some(other))
        .unwrap();
    assert_eq!(value.references[0].1, "OTHER-ATTR");
}

#[test]
fn syntax_emission_is_distinct_from_sink_instance_validation() {
    let text = "[reqif.header]\ntitle = 'incomplete'\n";
    let mut recording = OwnedRecording::default();
    emit(&source("raw.toml", text), &mut recording).unwrap();
    assert!(!errors(text).is_empty());
    assert!(recording.stack.is_empty());
}

#[test]
fn schema_drives_other_family_scalar_types_and_reference_lists() {
    let text = r#"[[reqif.content.datatypes.real]]
min = 0.0
max = 10.0
accuracy = 2
[[reqif.content.spec_objects]]
[[reqif.content.spec_objects.values.boolean]]
value = true
definition = 'BOOL'
[[reqif.content.spec_objects.values.date]]
value = '2026-07-31T12:00:00Z'
[[reqif.content.spec_objects.values.enumeration]]
values = ['FIRST', 'SECOND']
[[reqif.content.specifications]]
[[reqif.content.specifications.hierarchy]]
object = 'REQ'
[[reqif.content.specifications.hierarchy.children]]
object = 'OTHER'
"#;
    let mut recording = OwnedRecording::default();
    emit(&source("families.toml", text), &mut recording).unwrap();
    let real = recording
        .nodes
        .iter()
        .find(|node| {
            node.class == NodeClass::Concrete(N::DatatypeDefinitionReal.try_into().unwrap())
        })
        .unwrap();
    assert_eq!(real.attributes[0].1, Value::Float(0.0));
    assert_eq!(real.attributes[2].1, Value::Integer(2));
    let date = recording
        .nodes
        .iter()
        .find(|node| node.class == NodeClass::Concrete(N::AttributeValueDate.try_into().unwrap()))
        .unwrap();
    assert!(matches!(date.attributes[0].1, Value::DateTime(_)));
    let enumeration = recording
        .nodes
        .iter()
        .find(|node| {
            node.class == NodeClass::Concrete(N::AttributeValueEnumeration.try_into().unwrap())
        })
        .unwrap();
    assert_eq!(
        enumeration
            .references
            .iter()
            .map(|(role, id, _)| (*role, id.as_str()))
            .collect::<Vec<_>>(),
        [(R::Values, "FIRST"), (R::Values, "SECOND")]
    );
    let hierarchy: Vec<_> = recording
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| node.class == NodeClass::Concrete(N::SpecHierarchy.try_into().unwrap()))
        .collect();
    assert_eq!(hierarchy[1].1.parent, Some(hierarchy[0].0));
    let boolean = "[[reqif.content.datatypes.boolean]]\nidentifier = 'BOOL'\nlast_change = '2026-07-31T12:00:00Z'\n";
    let store = Store::join(vec![
        fragment("boolean.toml", boolean),
        fragment("header.toml", HEADER),
    ])
    .unwrap();
    assert!(store.find("BOOL").is_some());
}

#[test]
fn structural_enumerations_join_with_owned_literals_and_values() {
    let text = format!(
        r#"{HEADER}
[[reqif.content.datatypes.enumeration]]
identifier = 'DT-STATUS'
last_change = '2026-07-31T12:00:00Z'
[[reqif.content.datatypes.enumeration.specified_values]]
identifier = 'ENUM-DRAFT'
last_change = '2026-07-31T12:00:00Z'
[reqif.content.datatypes.enumeration.specified_values.properties]
key = 1
other_content = ''

[[reqif.content.spec_types.spec_object_types]]
identifier = 'TYPE'
last_change = '2026-07-31T12:00:00Z'
[[reqif.content.spec_types.spec_object_types.attributes]]
identifier = 'AD-STATUS'
last_change = '2026-07-31T12:00:00Z'
datatype = 'DT-STATUS'
multi_valued = false

[[reqif.content.spec_objects]]
identifier = 'REQ'
last_change = '2026-07-31T12:00:00Z'
type = 'TYPE'
[[reqif.content.spec_objects.values.enumeration]]
definition = 'AD-STATUS'
values = ['ENUM-DRAFT']
"#
    );
    let store = Store::join(vec![fragment("enumeration.toml", &text)]).unwrap();
    assert_eq!(store.of_kind(N::DatatypeDefinitionEnumeration).count(), 1);
    assert_eq!(store.of_kind(N::AttributeDefinitionEnumeration).count(), 1);
    assert_eq!(store.of_kind(N::AttributeValueEnumeration).count(), 1);
    let literal = store.node(store.find("ENUM-DRAFT").unwrap()).unwrap();
    assert_eq!(literal.parent(), store.find("DT-STATUS"));
    let (_, value) = store.of_kind(N::AttributeValueEnumeration).next().unwrap();
    assert_eq!(value.reference(R::Values), store.find("ENUM-DRAFT"));
}

#[test]
fn unknown_fields_are_rejected_at_every_level() {
    for text in [
        "typo = true\n[reqif]\n".into(),
        "[reqif]\ntypo = true\n".into(),
        format!("{HEADER}typo = true\n"),
        "[reqif.content]\ntypo = true\n".into(),
        "[reqif.content.datatypes]\ntypo = true\n".into(),
        format!("{TYPES}typo = true\n"),
        "[reqif.content.spec_types]\ntypo = true\n".into(),
        TYPES.replace(
            "identifier = \"TYPE\"",
            "typo = true\nidentifier = \"TYPE\"",
        ),
        TYPES.replace("datatype = \"DT\"", "typo = true\ndatatype = \"DT\""),
        OBJECTS.replace("type = \"TYPE\"", "typo = true\ntype = \"TYPE\""),
        format!("{OBJECTS}typo = true\n"),
        format!("{OBJECTS}[reqif.content.spec_objects.values]\ntypo = true\n"),
    ] {
        let diagnostics = errors(&text);
        assert!(
            diagnostics[0].message.contains("unknown field `typo`"),
            "{text}: {diagnostics:?}"
        );
    }
    for text in [
        "[reqif]\n[[requirement]]",
        "[reqif.content.spec_types]\nattributes = []",
        "[reqif.content.spec_objects]\nmax_length = 5",
    ] {
        assert!(!errors(text).is_empty());
    }
}

#[test]
fn syntax_errors_preserve_frontend_span_and_path() {
    for text in [
        "[reqif]\nlang = @\n",
        "# \u{e9}\n[reqif]\nlang = 42\n",
        "[reqif]\nlang = \"unterminated",
    ] {
        let diagnostics = errors(text);
        let location = diagnostics[0].location.as_ref().unwrap();
        assert_eq!(location.path, Path::new("invalid.toml"));
        let span = location.span.clone().unwrap();
        assert!(text.get(span.clone()).is_some());
        assert!(span.start >= text.find("lang").unwrap());
    }
    let text = "[reqif]\nlang = @\n";
    let frontend = toml_edit::Document::parse(text).unwrap_err();
    let diagnostic = errors(text).remove(0);
    assert_eq!(diagnostic.location.unwrap().span, frontend.span());
    assert_eq!(diagnostic.message, frontend.message());
}

#[test]
fn duplicate_keys_and_missing_required_fields_are_rejected() {
    for text in [
        "[reqif]\nlang = 'en'\nlang = 'de'\n".into(),
        format!("{HEADER}[reqif.header]\n"),
        format!("{OBJECTS}value = 'duplicate'\n"),
    ] {
        assert!(errors(&text)[0].message.contains("duplicate"));
    }
    assert!(errors("")[0].message.contains("missing field `reqif`"));
    for (text, fields) in [
        (
            HEADER,
            &[
                "identifier",
                "creation_time",
                "reqif_tool_id",
                "reqif_version",
                "source_tool_id",
                "title",
            ][..],
        ),
        (
            TYPES,
            &["identifier", "last_change", "datatype", "max_length"][..],
        ),
        (
            OBJECTS,
            &["identifier", "last_change", "type", "definition", "value"][..],
        ),
    ] {
        for field in fields {
            let text = text
                .lines()
                .filter(|line| !line.starts_with(&format!("{field} =")))
                .collect::<Vec<_>>()
                .join("\n");
            assert!(!errors(&text).is_empty(), "missing {field}");
        }
    }
}

#[test]
fn wrong_toml_shapes_and_scalar_types_are_not_coerced() {
    for text in [
        "reqif = []".into(),
        "[[reqif]]".into(),
        "[reqif]\nheader = []".into(),
        "[reqif]\ncontent = []".into(),
        "[reqif.content]\ndatatypes = []".into(),
        "[reqif.content]\nspec_types = []".into(),
        "[reqif.content.datatypes.string]".into(),
        "[reqif.content]\nspec_objects = [['ATTR', 'Hello']]".into(),
        "[[reqif.content.spec_objects]]\nvalues = []".into(),
        HEADER.replace("\"2026-07-31T12:00:00Z\"", "2026-07-31T12:00:00Z"),
        TYPES.replace("\"2026-07-31T12:00:00Z\"", "2026-07-31T12:00:00Z"),
        TYPES.replace("max_length = 5", "max_length = 5.0"),
        TYPES.replace("is_editable = false", "is_editable = 'false'"),
        OBJECTS.replace("value = \"Hello\"", "value = 123"),
        OBJECTS.replace("type = \"TYPE\"", "type = ['TYPE']"),
        OBJECTS.replace(
            "[[reqif.content.spec_objects]]",
            "[reqif.content.spec_objects]",
        ),
    ] {
        let mut recording = OwnedRecording::default();
        assert!(
            emit(&source("invalid.toml", &text), &mut recording).is_err(),
            "{text}"
        );
    }
}

#[test]
fn inline_tables_arrays_and_aliases_follow_the_same_model_walk() {
    let text = r#"reqif = { content = { datatypes = { string = [{ max_length = 5 }] }, spec_objects = [{ values = { string = [{ the_value = 'Hi', definition = 'ATTR' }] } }] } }"#;
    let mut recording = OwnedRecording::default();
    emit(&source("inline.toml", text), &mut recording).unwrap();
    assert!(recording.stack.is_empty());
    assert!(recording.nodes.iter().any(|node| {
        node.attributes
            .iter()
            .any(|(kind, value, _)| *kind == A::TheValue && value.as_str() == Some("Hi"))
    }));
    assert!(
        !errors(&OBJECTS.replace("value = \"Hello\"", "value = 'Hello'\nthe_value = 'Hello'"))
            .is_empty()
    );
}

#[test]
fn semantic_constraints_are_checked_when_joining() {
    for (text, expected) in [
        (OBJECTS.replace("Hello", "Too long"), "max_length"),
        (
            OBJECTS.replace("2026-07-31T12:00:00Z", "not a date"),
            "RFC3339",
        ),
        (OBJECTS.replace("\"REQ\"", "\"bad id\""), "NCName"),
        (OBJECTS.replace("\"TYPE\"", "\"missing\""), "missing"),
    ] {
        let diagnostics = Store::join(vec![
            fragment("invalid.toml", &text),
            fragment("types.toml", TYPES),
            fragment("header.toml", HEADER),
        ])
        .err()
        .expect("invalid semantics accepted");
        assert!(
            diagnostics
                .iter()
                .any(|error| error.message.contains(expected)),
            "{diagnostics:?}"
        );
    }
    assert!(
        Store::join(vec![
            fragment(
                "negative.toml",
                &TYPES.replace("max_length = 5", "max_length = -1")
            ),
            fragment("header.toml", HEADER)
        ])
        .is_err()
    );
}

#[test]
fn extracted_offsets_must_fit_before_emitting() {
    let mut sink = OwnedRecording::default();
    for text in [HEADER, "[reqif"] {
        let errors = emit_at(&source("embedded.toml", text), usize::MAX, &mut sink).unwrap_err();
        assert!(errors[0].message.contains("offset"), "{errors:?}");
        let location = errors[0].location.as_ref().unwrap();
        assert_eq!(location.path, Path::new("embedded.toml"));
        assert_eq!(location.span, None);
        assert!(sink.nodes.is_empty());
    }

    let mut offset_sink = OffsetSink {
        sink: &mut sink,
        offset: usize::MAX,
    };
    let error = offset_sink
        .emit(
            Event::BeginNode {
                class: NodeClass::Concrete(N::Root.try_into().unwrap()),
                role: None,
            },
            0..1,
        )
        .unwrap_err();
    assert!(error.message.contains("offset"), "{error}");
    assert!(sink.nodes.is_empty());
}

#[test]
fn emit_at_offsets_syntax_binding_and_event_spans_once() {
    let offset = 37;
    for text in [
        "[reqif]\nlang = @\n",
        "[reqif]\nlang = 42\n",
        "[reqif]\ntypo = true\n",
        "",
    ] {
        let mut recording = OwnedRecording::default();
        let plain = emit(&source("embedded.rs", text), &mut recording).unwrap_err();
        let shifted = emit_at(&source("embedded.rs", text), offset, &mut recording).unwrap_err();
        let span = plain[0].location.as_ref().unwrap().span.clone().unwrap();
        assert_eq!(
            shifted[0].location.as_ref().unwrap().span,
            Some(span.start + offset..span.end + offset)
        );
        assert_eq!(
            shifted[0].location.as_ref().unwrap().path,
            Path::new("embedded.rs")
        );
    }
    let mut plain = OwnedRecording::default();
    let mut shifted = OwnedRecording::default();
    emit(&source("embedded.rs", OBJECTS), &mut plain).unwrap();
    emit_at(&source("embedded.rs", OBJECTS), offset, &mut shifted).unwrap();
    for (plain, shifted) in plain.nodes.iter().zip(&shifted.nodes) {
        assert_eq!(
            shifted.span,
            plain.span.start + offset..plain.span.end + offset
        );
        for ((_, _, span), (_, _, shifted)) in plain.attributes.iter().zip(&shifted.attributes) {
            assert_eq!(*shifted, span.start + offset..span.end + offset);
        }
        for ((_, _, span), (_, _, shifted)) in plain.references.iter().zip(&shifted.references) {
            assert_eq!(*shifted, span.start + offset..span.end + offset);
        }
    }
}

#[test]
fn emit_at_forwards_sink_diagnostics_without_shifting_again() {
    struct Reject;
    impl EventSink for Reject {
        fn emit(&mut self, _: Event<'_>, span: Range<usize>) -> Result<(), Diagnostic> {
            let mut diagnostic = Diagnostic::at("original.rs", Some(span), "sink rejected");
            diagnostic.related.push(
                Diagnostic::at("other.rs", Some(1..3), "related")
                    .location
                    .unwrap(),
            );
            Err(diagnostic)
        }
    }
    let mut recording = OwnedRecording::default();
    let text = "[reqif]\n";
    emit(&source("extracted", text), &mut recording).unwrap();
    let span = recording.nodes[0].span.clone();
    let error = emit_at(&source("extracted", text), 100, &mut Reject)
        .unwrap_err()
        .remove(0);
    assert_eq!(
        error.location.as_ref().unwrap().path,
        Path::new("original.rs")
    );
    assert_eq!(
        error.location.as_ref().unwrap().span,
        Some(span.start + 100..span.end + 100)
    );
    assert_eq!(error.related[0].span, Some(1..3));

    let text = "[reqif.header]\ntitle = 'incomplete'\n";
    let original = source("original.rs", &format!("{}{}", " ".repeat(100), text));
    let mut builder = ResourceBuilder::new(original);
    let diagnostic = emit_at(&source("original.rs", text), 100, &mut builder)
        .unwrap_err()
        .remove(0);
    let span = diagnostic.location.unwrap().span.unwrap();
    assert!(
        span.start >= 100 && span.end <= 100 + text.len(),
        "{span:?}"
    );
}
