use reqif_core::{
    events::{Event, EventSink, Value},
    loader::ResourceLoader,
    model::kinds::{ReqIfAssociationKind as R, ReqIfAttributeKind as A, ReqIfNodeKind as N},
    source::LoadedSource,
    store::{Diagnostic, Store},
};
use reqif_xml::{NAMESPACE, XmlLoader, load, write};

fn source(text: &str) -> LoadedSource {
    LoadedSource::new("test.reqif".into(), text.into())
}
fn fixture() -> String {
    format!(
        r#"<REQ-IF xmlns="{NAMESPACE}" xml:lang="en"><THE-HEADER><REQ-IF-HEADER IDENTIFIER="DOC"><COMMENT>comment</COMMENT><CREATION-TIME>2026-09-07T00:00:00Z</CREATION-TIME><REPOSITORY-ID>repo</REPOSITORY-ID><REQ-IF-TOOL-ID>test</REQ-IF-TOOL-ID><REQ-IF-VERSION>1.0</REQ-IF-VERSION><SOURCE-TOOL-ID>test</SOURCE-TOOL-ID><TITLE>title</TITLE></REQ-IF-HEADER></THE-HEADER><CORE-CONTENT><REQ-IF-CONTENT><DATATYPES><DATATYPE-DEFINITION-STRING IDENTIFIER="DT" LAST-CHANGE="2026-09-07T00:00:00Z" MAX-LENGTH="1000" DESC="description" LONG-NAME="text"><ALTERNATIVE-ID><ALTERNATIVE-ID IDENTIFIER="external id"/></ALTERNATIVE-ID></DATATYPE-DEFINITION-STRING></DATATYPES><SPEC-TYPES><SPEC-OBJECT-TYPE IDENTIFIER="TYPE" LAST-CHANGE="2026-09-07T00:00:00Z"><SPEC-ATTRIBUTES><ATTRIBUTE-DEFINITION-STRING IDENTIFIER="ATTR" LAST-CHANGE="2026-09-07T00:00:00Z" IS-EDITABLE="1"><DEFAULT-VALUE><ATTRIBUTE-VALUE-STRING THE-VALUE="default"><DEFINITION><ATTRIBUTE-DEFINITION-STRING-REF>ATTR</ATTRIBUTE-DEFINITION-STRING-REF></DEFINITION></ATTRIBUTE-VALUE-STRING></DEFAULT-VALUE><TYPE><DATATYPE-DEFINITION-STRING-REF>DT</DATATYPE-DEFINITION-STRING-REF></TYPE></ATTRIBUTE-DEFINITION-STRING></SPEC-ATTRIBUTES></SPEC-OBJECT-TYPE></SPEC-TYPES><SPEC-OBJECTS><SPEC-OBJECT IDENTIFIER="OBJ" LAST-CHANGE="2026-09-07T00:00:00Z"><VALUES><ATTRIBUTE-VALUE-STRING THE-VALUE="value"><DEFINITION><ATTRIBUTE-DEFINITION-STRING-REF>ATTR</ATTRIBUTE-DEFINITION-STRING-REF></DEFINITION></ATTRIBUTE-VALUE-STRING></VALUES><TYPE><SPEC-OBJECT-TYPE-REF>TYPE</SPEC-OBJECT-TYPE-REF></TYPE></SPEC-OBJECT></SPEC-OBJECTS></REQ-IF-CONTENT></CORE-CONTENT></REQ-IF>"#
    )
}
fn store(xml: &str) -> Store {
    Store::join(vec![XmlLoader.load(source(xml)).unwrap()]).unwrap()
}
fn output(store: &Store) -> String {
    let mut out = Vec::new();
    write(store, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn compact_objects_can_reference_imported_types_without_compact_values() {
    let xml = fixture();
    let compact = "[reqif]\nspec-object = [{id = 'NEW-REQ', type = 'TYPE'}]\n";
    let store = Store::join(vec![
        load(source(&xml)).unwrap(),
        reqif_toml::load(LoadedSource::new("compact.toml".into(), compact.into())).unwrap(),
    ])
    .unwrap();
    let object = store.node(store.find("NEW-REQ").unwrap()).unwrap();
    assert_eq!(object.reference(R::Type), store.find("TYPE"));

    let compact = compact.replace("type = 'TYPE'", "type = 'TYPE', values = {text = 'value'}");
    let diagnostics = Store::join(vec![
        load(source(&xml)).unwrap(),
        reqif_toml::load(LoadedSource::new("compact.toml".into(), compact.clone())).unwrap(),
    ])
    .err()
    .expect("an imported type must not expose implicit compact keys");
    let diagnostic = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.message.contains("has no compact attribute keys"))
        .expect("missing compact-key diagnostic");
    let location = diagnostic.location.as_ref().unwrap();
    assert_eq!(location.path, std::path::Path::new("compact.toml"));
    assert_eq!(&compact[location.span.clone().unwrap()], "'TYPE'");
}

fn xhtml_document() -> Store {
    let toml = r#"
[[reqif.datatype]]
id = 'DT'
kind = 'xhtml'
[[reqif.attribute-definition]]
id = 'AD'
key = 'text'
datatype = 'DT'
[[reqif.spec-object-type]]
id = 'TYPE'
attributes = ['AD']
[[reqif.spec-object]]
id = 'REQ'
type = 'TYPE'
[reqif.spec-object.values]
text = '<p xml:lang="en">A &amp; <strong>B</strong><br/>tail</p>'
"#;
    Store::join(vec![reqif_toml::load(source(toml)).unwrap()]).unwrap()
}

fn enumeration_document() -> Store {
    let toml = r#"
[[reqif.datatype]]
id = 'DT-STATUS'
kind = 'enumeration'
specified_values = [
  {id = 'ENUM-DRAFT', key = 1, other_content = '', long_name = 'Draft'},
  {id = 'ENUM-DONE', key = 2, other_content = 'completed', long_name = 'Done'},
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
    Store::join(vec![reqif_toml::load(source(toml)).unwrap()]).unwrap()
}

#[test]
fn enumerations_and_defaults_roundtrip() {
    let first = enumeration_document();
    let xml = output(&first);
    for spelling in [
        "DATATYPE-DEFINITION-ENUMERATION",
        "ENUM-VALUE",
        "EMBEDDED-VALUE",
        "ATTRIBUTE-DEFINITION-ENUMERATION",
        "ATTRIBUTE-VALUE-ENUMERATION",
        "SPECIFIED-VALUES",
        "PROPERTIES",
        "MULTI-VALUED=\"true\"",
        "KEY=\"2\"",
        "OTHER-CONTENT=\"completed\"",
        "<ENUM-VALUE-REF>ENUM-DONE</ENUM-VALUE-REF>",
    ] {
        assert!(xml.contains(spelling), "missing {spelling}");
    }
    let second = store(&xml);
    assert_eq!(output(&second), xml);
    assert_eq!(second.of_kind(N::EnumValue).count(), 2);
    let (_, value) = second.of_kind(N::AttributeValueEnumeration).next().unwrap();
    assert_eq!(
        value
            .references()
            .iter()
            .filter(|reference| reference.role == R::Values)
            .count(),
        2
    );

    let definition = xml.find("<ATTRIBUTE-DEFINITION-ENUMERATION ").unwrap();
    let insert = definition + xml[definition..].find('>').unwrap() + 1;
    let default = "\n            <DEFAULT-VALUE><ATTRIBUTE-VALUE-ENUMERATION><DEFINITION><ATTRIBUTE-DEFINITION-ENUMERATION-REF>AD-STATUS</ATTRIBUTE-DEFINITION-ENUMERATION-REF></DEFINITION><VALUES><ENUM-VALUE-REF>ENUM-DRAFT</ENUM-VALUE-REF></VALUES></ATTRIBUTE-VALUE-ENUMERATION></DEFAULT-VALUE>";
    let with_default = format!("{}{default}{}", &xml[..insert], &xml[insert..]);
    let default_store = store(&with_default);
    assert_eq!(
        default_store.of_kind(N::AttributeValueEnumeration).count(),
        2
    );
    let exported = output(&default_store);
    assert_eq!(output(&store(&exported)), exported);

    let duplicate_default = with_default.replacen(
        "<VALUES><ENUM-VALUE-REF>ENUM-DRAFT</ENUM-VALUE-REF></VALUES>",
        "<VALUES><ENUM-VALUE-REF>ENUM-DRAFT</ENUM-VALUE-REF><ENUM-VALUE-REF>ENUM-DRAFT</ENUM-VALUE-REF></VALUES>",
        1,
    );
    let errors = Store::join(vec![load(source(&duplicate_default)).unwrap()])
        .err()
        .expect("duplicate enumeration default accepted");
    assert!(
        errors
            .iter()
            .any(|error| error.message.contains("duplicate enumeration value"))
    );
}

#[test]
fn compact_xhtml_roundtrips_as_payload_not_escaped_markup() {
    let first = xhtml_document();
    let xml = output(&first);
    assert!(xml.contains("<DATATYPE-DEFINITION-XHTML"));
    assert!(xml.contains("<ATTRIBUTE-DEFINITION-XHTML"));
    assert!(xml.contains("<THE-VALUE>"));
    assert!(xml.contains("<p xml:lang=\"en\">A &amp; <strong>B</strong><br></br>tail</p>"));
    let second = store(&xml);
    assert_eq!(output(&second), xml);
    assert_eq!(
        first.of_kind(N::XhtmlContent).next().unwrap().1.payloads()[0].content,
        second.of_kind(N::XhtmlContent).next().unwrap().1.payloads()[0].content
    );
}

#[test]
fn inherited_xhtml_prefixes_defaults_and_original_values_roundtrip() {
    let xml = output(&xhtml_document());
    let payload = "<x:p xml:lang='en'>A &amp; <x:em title='&quot;&#9;&#13;'>B</x:em></x:p>";
    let start = xml.find("<div xmlns=").unwrap();
    let end = start + xml[start..].find("</div>").unwrap() + "</div>".len();
    let xml = format!("{}{}{}", &xml[..start], payload, &xml[end..])
        .replace(
            "<REQ-IF xmlns=",
            "<REQ-IF xmlns:x='http://www.w3.org/1999/xhtml' xmlns=",
        )
        .replace(
            "<ATTRIBUTE-VALUE-XHTML>",
            "<ATTRIBUTE-VALUE-XHTML IS-SIMPLIFIED='true'>",
        )
        .replace(
            "</THE-VALUE>",
            &format!("</THE-VALUE><THE-ORIGINAL-VALUE>{payload}</THE-ORIGINAL-VALUE>"),
        );
    let first = store(&xml);
    assert_eq!(first.of_kind(N::XhtmlContent).count(), 2);
    let (_, value) = first.of_kind(N::AttributeValueXhtml).next().unwrap();
    assert_eq!(
        value.attribute(A::IsSimplified),
        Some(&Value::Boolean(true))
    );
    assert!(value.children().iter().any(|c| c.role == R::OriginalValue));
    let exported = output(&first);
    assert!(exported.contains("<p xmlns=\"http://www.w3.org/1999/xhtml\""));
    assert_eq!(output(&store(&exported)), exported);

    let value_start = xml.find("<ATTRIBUTE-VALUE-XHTML").unwrap();
    let value_end =
        xml.find("</ATTRIBUTE-VALUE-XHTML>").unwrap() + "</ATTRIBUTE-VALUE-XHTML>".len();
    let default = format!(
        "<DEFAULT-VALUE>{}</DEFAULT-VALUE>",
        &xml[value_start..value_end]
    );
    let definition = xml.find("<ATTRIBUTE-DEFINITION-XHTML ").unwrap();
    let insert = definition + xml[definition..].find('>').unwrap() + 1;
    let xml = format!("{}{default}{}", &xml[..insert], &xml[insert..]);
    let first = store(&xml);
    assert_eq!(first.of_kind(N::AttributeValueXhtml).count(), 2);
    assert_eq!(output(&store(&output(&first))), output(&first));
}

#[test]
fn xhtml_rejects_invalid_blocks_namespaces_and_payloads_with_positions() {
    let xml = output(&xhtml_document());
    let start = xml.find("<div xmlns=").unwrap();
    let end = start + xml[start..].find("</div>").unwrap() + "</div>".len();
    for bad in [
        "",
        "<p/>",
        "<div xmlns='urn:foreign'/>",
        "<p xmlns='http://www.w3.org/1999/xhtml'/><p xmlns='http://www.w3.org/1999/xhtml'/>",
        "<div xmlns='http://www.w3.org/1999/xhtml'><script/></div>",
        "<div xmlns='http://www.w3.org/1999/xhtml'><unknown/></div>",
        "<div xmlns='http://www.w3.org/1999/xhtml' xmlns:f='urn:foreign' f:a='b'/>",
        "<div xmlns='http://www.w3.org/1999/xhtml'>&unknown;</div>",
        "<div xmlns='http://www.w3.org/1999/xhtml'>&#0;</div>",
        "<div xmlns='http://www.w3.org/1999/xhtml'><?bad?></div>",
        "<!DOCTYPE div><div xmlns='http://www.w3.org/1999/xhtml'/>",
        "<div xmlns='http://www.w3.org/1999/xhtml'>",
    ] {
        let input = format!("{}{}{}", &xml[..start], bad, &xml[end..]);
        let errors = load(source(&input)).err().expect(bad);
        let location = errors[0].location.as_ref().unwrap();
        assert_eq!(location.path.to_str(), Some("test.reqif"));
        assert!(location.span.is_some());
    }
}

#[test]
fn xhtml_mixed_content_whitespace_survives_import_and_export() {
    let xml = output(&xhtml_document());
    let start = xml.find("<div xmlns=").unwrap();
    let end = start + xml[start..].find("</div>").unwrap() + "</div>".len();
    let block =
        "<x:div><x:pre xml:space='preserve'> \n a\t<x:em>b</x:em> c&#13;\n </x:pre> tail </x:div>";
    let xml = format!("{}{}{}", &xml[..start], block, &xml[end..]).replace(
        "<REQ-IF xmlns=",
        "<REQ-IF xmlns:x='http://www.w3.org/1999/xhtml' xmlns=",
    );
    let first = store(&xml);
    let payload = &first.of_kind(N::XhtmlContent).next().unwrap().1.payloads()[0].content;
    let doc = roxmltree::Document::parse(payload).unwrap();
    let pre = doc.root_element().first_element_child().unwrap();
    assert_eq!(pre.first_child().unwrap().text(), Some(" \n a\t"));
    assert_eq!(pre.last_child().unwrap().text(), Some(" c\r\n "));
    assert_eq!(
        doc.root_element().last_child().unwrap().text(),
        Some(" tail ")
    );
    let exported = output(&first);
    assert_eq!(output(&store(&exported)), exported);
}

#[test]
fn roundtrip_and_resolved_references() {
    let first = store(&fixture());
    assert_eq!(first.of_kind(N::AlternativeId).count(), 1);
    let xml = output(&first);
    assert!(xml.contains("<REQ-IF-VERSION>1.0</REQ-IF-VERSION>"));
    assert!(xml.contains("<ALTERNATIVE-ID>\n            <ALTERNATIVE-ID IDENTIFIER=\"external id\"/>\n          </ALTERNATIVE-ID>"));
    let second = store(&xml);
    assert_eq!(second.of_kind(N::AlternativeId).count(), 1);
    assert_eq!(output(&second), xml);
    assert_eq!(first.nodes().count(), second.nodes().count());
    assert_eq!(
        second
            .of_kind(N::Header)
            .next()
            .unwrap()
            .1
            .string(A::ReqIfVersion),
        Some("1.2")
    );
    let obj = second.node(second.find("OBJ").unwrap()).unwrap();
    assert_eq!(obj.reference(R::Type), second.find("TYPE"));
    assert_eq!(second.of_kind(N::AttributeValueString).count(), 2);
}

#[test]
fn model_identifier_whitespace_is_normalized_without_trimming_strings() {
    let xml = fixture()
        .replace("IDENTIFIER=\"DOC\"", "IDENTIFIER=\"  DOC  \"")
        .replace("IDENTIFIER=\"TYPE\"", "IDENTIFIER=\" &#9;TYPE&#13;\n \"")
        .replace(
            "<SPEC-OBJECT-TYPE-REF>TYPE",
            "<SPEC-OBJECT-TYPE-REF>\n &#9;TYPE&#13; ",
        )
        .replace("external id", " &#9;external id&#13; ")
        .replace("THE-VALUE=\"value\"", "THE-VALUE=\" &#9;value&#13; \"");
    let first = store(&xml);
    assert!(first.find("DOC").is_some());
    let obj = first.node(first.find("OBJ").unwrap()).unwrap();
    assert_eq!(obj.reference(R::Type), Some(first.find("TYPE").unwrap()));

    let exported = output(&first);
    assert!(exported.contains("IDENTIFIER=\"DOC\""));
    assert!(exported.contains("IDENTIFIER=\"TYPE\""));
    assert!(exported.contains("<SPEC-OBJECT-TYPE-REF>TYPE</SPEC-OBJECT-TYPE-REF>"));
    let second = store(&exported);
    let alternative = second.of_kind(N::AlternativeId).next().unwrap().1;
    assert_eq!(alternative.string(A::Identifier), Some(" \texternal id\r "));
    assert!(
        second
            .of_kind(N::AttributeValueString)
            .any(|(_, node)| node.string(A::TheValue) == Some(" \tvalue\r "))
    );
}

#[test]
fn invalid_model_identifiers_report_original_attribute_value_bytes() {
    for raw in [" &#9;bad&#32;id&#13; ", " &#160;TYPE "] {
        let xml = fixture().replace("IDENTIFIER=\"TYPE\"", &format!("IDENTIFIER=\"{raw}\""));
        let errors = Store::join(vec![load(source(&xml)).unwrap()])
            .err()
            .unwrap();
        let diagnostic = errors
            .iter()
            .find(|error| error.message.contains("not a valid XML NCName"))
            .expect(raw);
        let location = diagnostic.location.as_ref().unwrap();
        assert_eq!(location.path.to_str(), Some("test.reqif"));
        assert_eq!(&xml[location.span.clone().unwrap()], raw);
    }
}

#[test]
fn every_exported_reference_resolves_to_a_unique_declaration_of_the_correct_kind() {
    for first in [
        store(&fixture()),
        primitive_document(),
        xhtml_document(),
        enumeration_document(),
    ] {
        let xml = output(&first);
        let document = roxmltree::Document::parse(&xml).unwrap();
        let references: Vec<_> = document
            .descendants()
            .filter(|node| node.is_element() && node.tag_name().name().ends_with("-REF"))
            .collect();
        assert_eq!(
            references.len(),
            first
                .nodes()
                .map(|(_, node)| node.references().len())
                .sum::<usize>()
        );
        assert!(!references.is_empty());
        for reference in references {
            let identifier = reference.text().unwrap();
            let kind = reference.tag_name().name().strip_suffix("-REF").unwrap();
            let declarations: Vec<_> = document
                .descendants()
                .filter(|node| {
                    node.is_element()
                        && node.tag_name().name() != "ALTERNATIVE-ID"
                        && node.attribute("IDENTIFIER") == Some(identifier)
                })
                .collect();
            assert_eq!(declarations.len(), 1, "{kind}: {identifier}");
            assert_eq!(declarations[0].tag_name().name(), kind);
            assert!(first.find(identifier).is_some());
        }
        let imported = store(&xml);
        assert_eq!(first.nodes().count(), imported.nodes().count());
        assert_eq!(
            first.of_kind(N::AlternativeId).count(),
            imported.of_kind(N::AlternativeId).count()
        );
        assert_eq!(
            semantics(&first, first.root()),
            semantics(&imported, imported.root())
        );
    }
}

#[test]
fn output_is_indented_without_padding_text_values() {
    let xml = output(&store(&fixture()));
    assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<REQ-IF"));
    assert!(xml.contains("\n  <THE-HEADER>\n    <REQ-IF-HEADER IDENTIFIER=\"DOC\">\n"));
    assert!(xml.contains("\n      <TITLE>title</TITLE>\n    </REQ-IF-HEADER>\n  </THE-HEADER>\n"));
    assert!(xml.ends_with("\n  </CORE-CONTENT>\n</REQ-IF>\n"));
    assert!(!xml.contains("><"));
    assert!(!xml.contains('\t'));
}

#[test]
fn unicode_escaping_and_whitespace_are_lossless() {
    let value = "\u{65e5}\u{672c} \u{1f600} &amp; &lt; &gt; &quot; &apos; &#9;&#10;&#13;";
    let xml = fixture().replace("THE-VALUE=\"value\"", &format!("THE-VALUE=\"{value}\""));
    let first = store(&xml);
    let expected = "\u{65e5}\u{672c} \u{1f600} & < > \" ' \t\n\r";
    assert!(
        first
            .of_kind(N::AttributeValueString)
            .any(|(_, n)| n.string(A::TheValue) == Some(expected))
    );
    let exported = output(&first);
    let second = store(&exported);
    assert!(
        second
            .of_kind(N::AttributeValueString)
            .any(|(_, n)| n.string(A::TheValue) == Some(expected))
    );
    assert!(exported.contains("&#9;&#10;&#13;"));
}

#[test]
fn namespace_prefixes_are_accepted() {
    let xml = fixture().replace("xmlns=", "xmlns:r=");
    let xml = xml
        .replace("</", "</r:")
        .replace('<', "<r:")
        .replace("<r:/r:", "</r:");
    assert_eq!(output(&store(&xml)), output(&store(&fixture())));
}

#[test]
fn only_the_root_schema_location_hint_is_ignored() {
    let base = fixture();
    let expected = output(&store(&base));
    for prefix in ["xsi", "hint"] {
        let xml = base.replace(
            "<REQ-IF ",
            &format!(
                "<REQ-IF xmlns:{prefix}='http://www.w3.org/2001/XMLSchema-instance' \
                 {prefix}:schemaLocation='{NAMESPACE} missing-reqif-schema.xsd' "
            ),
        );
        assert_eq!(output(&store(&xml)), expected);
    }

    for xml in [
        base.replace("<REQ-IF ", "<REQ-IF schemaLocation='ignored' "),
        base.replace(
            "<REQ-IF ",
            "<REQ-IF xmlns:xsi='urn:wrong' xsi:schemaLocation='ignored' ",
        ),
        base.replace(
            "<REQ-IF ",
            "<REQ-IF xmlns:xsi='http://www.w3.org/2001/XMLSchema-instance' \
             xsi:noNamespaceSchemaLocation='ignored' ",
        ),
        base.replace(
            "<REQ-IF-HEADER ",
            "<REQ-IF-HEADER xmlns:xsi='http://www.w3.org/2001/XMLSchema-instance' \
             xsi:schemaLocation='ignored' ",
        ),
        base.replace(
            "<THE-HEADER>",
            "<THE-HEADER xmlns:xsi='http://www.w3.org/2001/XMLSchema-instance' \
             xsi:schemaLocation='ignored'>",
        ),
    ] {
        let errors = load(source(&xml)).err().expect(&xml);
        assert!(errors[0].message.contains("unknown"), "{errors:?}");
    }
}

#[test]
fn rejects_unknown_unsupported_and_malformed_xml() {
    let base = fixture();
    for xml in [
        base.replace(NAMESPACE, "urn:wrong"),
        base.replace(" xml:lang=\"en\"", " lang=\"en\""),
        base.replace("MAX-LENGTH=\"1000\"", "MAX-LENGTH=\"1000\" UNKNOWN=\"x\""),
        base.replace("<TITLE>title</TITLE>", "<UNKNOWN/>"),
        base.replace("<TITLE>title</TITLE>", "<TITLE><UNKNOWN/></TITLE>"),
        base.replace(
            "<TITLE>title</TITLE>",
            "<TITLE>title</TITLE><TITLE>other</TITLE>",
        ),
        base.replace("<DATATYPES>", "<DATATYPES bad=\"x\">"),
        base.replace("<DATATYPES>", "<DATATYPES>unexpected"),
        base.replace(
            "DATATYPE-DEFINITION-STRING",
            "DATATYPE-DEFINITION-ENUMERATION",
        ),
        base.replace("DATATYPE-DEFINITION-STRING", "DATATYPE-DEFINITION-XHTML"),
        base.replace("<CORE-CONTENT>", "<TOOL-EXTENSIONS/><CORE-CONTENT>"),
        base.replace("<THE-HEADER>", "<THE-HEADER/><THE-HEADER>"),
        base.replace("<REQ-IF-VERSION>1.0", "<REQ-IF-VERSION>1.2"),
        base.replace("<REQ-IF-VERSION>1.0", "<REQ-IF-VERSION>2.0"),
        base.replace("SPEC-OBJECT-TYPE-REF", "DATATYPE-DEFINITION-STRING-REF"),
        base.replace("<TITLE>title", "<TITLE>&#0;"),
        base.replace("<TITLE>title", "<TITLE>&#xFFFF;"),
        base.replace("<TITLE>title", "<TITLE>\u{1}"),
        format!("<!DOCTYPE REQ-IF>{base}"),
        format!("<?xml version='1.1'?>{base}"),
        format!("<?xml version='1.0' encoding='UTF-16'?>{base}"),
        format!("<?xml version='1.0' standalone='maybe'?>{base}"),
        format!("\u{feff}<?xml version='1.1'?>{base}"),
        format!("\u{feff}<?xml version='1.0' encoding='UTF-16'?>{base}"),
        format!("\u{feff}<?xml version='1.0' standalone='maybe'?>{base}"),
        format!("<?unknown data?>{base}"),
        format!("<!DOCTYPE REQ-IF [<!ENTITY x 'title'>]>{base}"),
        base.replace("</REQ-IF>", ""),
    ] {
        assert!(load(source(&xml)).is_err(), "accepted {xml}");
    }
}

#[test]
fn unresolved_and_wrong_kind_references_fail_at_join_with_positions() {
    for reference in ["MISSING", "DT"] {
        let xml = fixture().replace(
            "<SPEC-OBJECT-TYPE-REF>TYPE",
            &format!("<SPEC-OBJECT-TYPE-REF>{reference}"),
        );
        let fragment = load(source(&xml)).unwrap();
        let errors = Store::join(vec![fragment]).err().unwrap();
        let span = errors[0].location.as_ref().unwrap().span.clone().unwrap();
        assert_eq!(&xml[span], reference);
    }
}

#[test]
fn sink_errors_are_forwarded_and_attribute_spans_are_original_bytes() {
    struct Sink;
    impl EventSink for Sink {
        fn emit(
            &mut self,
            event: Event<'_>,
            span: std::ops::Range<usize>,
        ) -> Result<(), Diagnostic> {
            if matches!(
                event,
                Event::Attribute {
                    kind: A::TheValue,
                    ..
                }
            ) {
                return Err(Diagnostic::at("sink", Some(span), "stop"));
            }
            Ok(())
        }
    }
    let xml = fixture().replace("THE-VALUE=\"default\"", "THE-VALUE=\"a&amp;b\"");
    let errors = reqif_xml::emit(&source(&xml), &mut Sink).unwrap_err();
    let location = errors[0].location.as_ref().unwrap();
    assert_eq!(location.path.to_str(), Some("sink"));
    assert_eq!(&xml[location.span.clone().unwrap()], "a&amp;b");
}

#[test]
fn toml_export_rejects_invalid_xml_characters_before_writing() {
    let toml = "[reqif.header]\nidentifier='DOC'\ncreation_time='2026-09-07T00:00:00Z'\nreqif_tool_id='test'\nreqif_version='1.2'\nsource_tool_id='test'\ntitle=\"bad\\u0000\"\n";
    let document = Store::join(vec![reqif_toml::load(source(toml)).unwrap()]).unwrap();
    let mut out = Vec::new();
    assert_eq!(
        write(&document, &mut out).unwrap_err().kind(),
        std::io::ErrorKind::InvalidData
    );
    assert!(out.is_empty());
}

#[test]
fn writer_propagates_io_errors() {
    struct Broken;
    impl std::io::Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    assert_eq!(
        write(&store(&fixture()), Broken).unwrap_err().kind(),
        std::io::ErrorKind::BrokenPipe
    );
}

#[test]
fn project_toml_exports_and_roundtrips() {
    let toml = include_str!("../../../requirements/project.toml");
    let original = Store::join(vec![reqif_toml::load(source(toml)).unwrap()]).unwrap();
    let xml = output(&original);
    let imported = store(&xml);
    assert_eq!(output(&imported), xml);
    assert_eq!(original.nodes().count(), imported.nodes().count());
}

fn primitive_document() -> Store {
    let mut toml = String::new();
    for kind in ["string", "boolean", "integer", "real", "date"] {
        toml.push_str(&format!(
            "[[reqif.datatype]]\nid='DT-{kind}'\nkind='{kind}'\n\
             [[reqif.attribute-definition]]\nid='AD-{kind}'\nkey='{kind}'\ndatatype='DT-{kind}'\n"
        ));
    }
    toml.push_str(
        r#"
[[reqif.spec-object-type]]
id = 'TYPE'
attributes = ['AD-string', 'AD-boolean', 'AD-integer', 'AD-real', 'AD-date']
[[reqif.spec-object]]
id = 'OBJ'
type = 'TYPE'
[reqif.spec-object.values]
string = "<&\"'\t\n\r>"
boolean = true
integer = -42
real = 1.25e-12
date = '2026-09-08T12:34:56.125+02:30'
[[reqif.spec-object]]
id = 'OTHER'
type = 'TYPE'
[[reqif.attribute-definition]]
id = 'REL-AD'
key = 'label'
datatype = 'DT-string'
[[reqif.spec-relation-type]]
id = 'REL-TYPE'
attributes = ['REL-AD']
[[reqif.spec-relation]]
id = 'REL'
type = 'REL-TYPE'
source = 'OBJ'
target = 'OTHER'
[reqif.spec-relation.values]
label = 'link & evidence'
[[reqif.attribute-definition]]
id = 'SPEC-AD'
key = 'revision'
datatype = 'DT-integer'
[[reqif.specification-type]]
id = 'SPEC-TYPE'
attributes = ['SPEC-AD']
[[reqif.specification]]
id = 'SPEC'
type = 'SPEC-TYPE'
children = ['OBJ', 'OTHER']
[reqif.specification.values]
revision = 3
[[reqif.relation-group-type]]
id = 'GROUP-TYPE'
"#,
    );
    Store::join(vec![reqif_toml::load(source(&toml)).unwrap()]).unwrap()
}

// Compare semantic trees, ignoring provenance, arena handles, and field order.
fn semantics(store: &Store, id: reqif_core::store::NodeId) -> String {
    let node = store.node(id).unwrap();
    let mut attrs: Vec<_> = node
        .attributes()
        .iter()
        .map(|a| format!("{:?}={:?}", a.kind, a.value))
        .collect();
    attrs.sort();
    let mut refs: Vec<_> = node
        .references()
        .iter()
        .map(|r| {
            let target = store.node(r.resolved.unwrap()).unwrap();
            format!(
                "{:?}={:?}:{:?}",
                r.role,
                target.kind(),
                target.string(A::Identifier)
            )
        })
        .collect();
    refs.sort();
    let mut children: Vec<_> = node
        .children()
        .iter()
        .map(|c| (format!("{:?}", c.role), semantics(store, c.node)))
        .collect();
    // Stable sorting preserves sibling order within each containment role.
    children.sort_by(|a, b| a.0.cmp(&b.0));
    format!("{:?} {attrs:?} {refs:?} {children:?}", node.kind())
}

#[test]
fn compact_primitives_relations_and_specifications_roundtrip_semantically() {
    let first = primitive_document();
    let xml = output(&first);
    let second = store(&xml);
    assert_eq!(
        semantics(&first, first.root()),
        semantics(&second, second.root())
    );
    assert_eq!(output(&second), xml);
    assert!(xml.contains("THE-VALUE=\"2026-09-08T12:34:56.125+02:30\""));
    assert!(xml.contains("&lt;&amp;&quot;&apos;&#9;&#10;&#13;&gt;"));
    assert_eq!(second.of_kind(N::RelationGroupType).count(), 1);
    assert_eq!(second.of_kind(N::SpecHierarchy).count(), 2);
    let rel = second.node(second.find("REL").unwrap()).unwrap();
    assert_eq!(rel.reference(R::Source), second.find("OBJ"));
    assert_eq!(rel.reference(R::Target), second.find("OTHER"));
    assert_eq!(
        second
            .of_kind(N::AttributeValueBoolean)
            .next()
            .unwrap()
            .1
            .attribute(A::TheValue),
        Some(&Value::Boolean(true))
    );
}

#[test]
fn hierarchy_nested_children_and_generic_editable_references() {
    let xml = output(&primitive_document());
    let object =
        "<OBJECT>\n                <SPEC-OBJECT-REF>OBJ</SPEC-OBJECT-REF>\n              </OBJECT>";
    assert!(xml.contains(object));
    let nested = r#"<CHILDREN><SPEC-HIERARCHY IDENTIFIER="NESTED" LAST-CHANGE="2026-09-08T00:00:00Z" IS-EDITABLE="false" IS-TABLE-INTERNAL="1"><OBJECT><SPEC-OBJECT-REF>OTHER</SPEC-OBJECT-REF></OBJECT><EDITABLE-ATTS/></SPEC-HIERARCHY></CHILDREN>"#;
    let editable = "<EDITABLE-ATTS><ATTRIBUTE-DEFINITION-STRING-REF>AD-string</ATTRIBUTE-DEFINITION-STRING-REF><ATTRIBUTE-DEFINITION-REAL-REF>AD-real</ATTRIBUTE-DEFINITION-REAL-REF></EDITABLE-ATTS>";
    let xml = xml.replacen(object, &format!("{object}{editable}{nested}"), 1);
    let first = store(&xml);
    let exported = output(&first);
    assert!(
        exported.contains("<ATTRIBUTE-DEFINITION-REAL-REF>AD-real</ATTRIBUTE-DEFINITION-REAL-REF>")
    );
    let second = store(&exported);
    assert_eq!(
        semantics(&first, first.root()),
        semantics(&second, second.root())
    );
    assert_eq!(second.of_kind(N::SpecHierarchy).count(), 3);
    let child = second.node(second.find("NESTED").unwrap()).unwrap();
    assert_eq!(child.attribute(A::IsEditable), Some(&Value::Boolean(false)));
    assert_eq!(
        child.attribute(A::IsTableInternal),
        Some(&Value::Boolean(true))
    );
    for replacement in ["MISSING", "REL-AD"] {
        let bad = xml.replace(
            "<ATTRIBUTE-DEFINITION-REAL-REF>AD-real",
            &format!("<ATTRIBUTE-DEFINITION-REAL-REF>{replacement}"),
        );
        assert!(Store::join(vec![load(source(&bad)).unwrap()]).is_err());
    }
    let bad = xml.replace("ATTRIBUTE-DEFINITION-REAL-REF", "ATTRIBUTE-DEFINITION-REF");
    assert!(load(source(&bad)).is_err());

    let bad = xml.replace(
        "<EDITABLE-ATTS><ATTRIBUTE-DEFINITION-STRING-REF>AD-string</ATTRIBUTE-DEFINITION-STRING-REF>",
        "<EDITABLE-ATTS><ATTRIBUTE-DEFINITION-REAL-REF>AD-string</ATTRIBUTE-DEFINITION-REAL-REF>",
    );
    assert_ne!(bad, xml);
    assert!(Store::join(vec![load(source(&bad)).unwrap()]).is_err());
}

#[test]
fn editable_reference_kind_is_checked_after_cross_resource_inference() {
    let base = fixture();
    let (header, _) = base.split_once("<CORE-CONTENT>").unwrap();
    let xml = format!(
        r#"{header}<CORE-CONTENT><REQ-IF-CONTENT>
<SPEC-TYPES><SPECIFICATION-TYPE IDENTIFIER="ST" LAST-CHANGE="2026-09-08T00:00:00Z"/></SPEC-TYPES>
<SPECIFICATIONS><SPECIFICATION IDENTIFIER="SPEC" LAST-CHANGE="2026-09-08T00:00:00Z">
<TYPE><SPECIFICATION-TYPE-REF>ST</SPECIFICATION-TYPE-REF></TYPE>
<CHILDREN><SPEC-HIERARCHY IDENTIFIER="H" LAST-CHANGE="2026-09-08T00:00:00Z">
<OBJECT><SPEC-OBJECT-REF>OBJ</SPEC-OBJECT-REF></OBJECT>
<EDITABLE-ATTS><ATTRIBUTE-DEFINITION-STRING-REF>AD</ATTRIBUTE-DEFINITION-STRING-REF></EDITABLE-ATTS>
</SPEC-HIERARCHY></CHILDREN>
</SPECIFICATION></SPECIFICATIONS></REQ-IF-CONTENT></CORE-CONTENT></REQ-IF>"#
    );
    let definitions = r#"
[[reqif.content.spec_types.spec_object_types]]
identifier = "TYPE"
last_change = "2026-09-08T00:00:00Z"
[[reqif.content.spec_types.spec_object_types.attributes]]
identifier = "AD"
last_change = "2026-09-08T00:00:00Z"
datatype = "DT"
[[reqif.content.spec_objects]]
identifier = "OBJ"
last_change = "2026-09-08T00:00:00Z"
type = "TYPE"
"#;
    let datatype = r#"
[[reqif.content.datatypes.string]]
identifier = "DT"
last_change = "2026-09-08T00:00:00Z"
max_length = 100
"#;
    let join = |xml: &str, reverse: bool| {
        let mut resources = vec![
            load(source(xml)).unwrap(),
            reqif_toml::load(LoadedSource::new(
                "definitions.toml".into(),
                definitions.into(),
            ))
            .unwrap(),
            reqif_toml::load(LoadedSource::new("datatype.toml".into(), datatype.into())).unwrap(),
        ];
        if reverse {
            resources.reverse();
        }
        Store::join(resources)
    };
    let bad = xml.replace(
        "ATTRIBUTE-DEFINITION-STRING-REF",
        "ATTRIBUTE-DEFINITION-REAL-REF",
    );
    for reverse in [false, true] {
        let document = join(&xml, reverse).unwrap();
        let hierarchy = document.node(document.find("H").unwrap()).unwrap();
        assert_eq!(
            hierarchy.reference(R::EditableAttributes),
            document.find("AD")
        );

        let diagnostics = join(&bad, reverse)
            .err()
            .expect("XML reference must match the inferred definition kind");
        let diagnostic = diagnostics
            .iter()
            .find(|diagnostic| {
                diagnostic.message.contains("AttributeDefinitionReal")
                    && diagnostic.message.contains("AttributeDefinitionString")
            })
            .expect("mismatched concrete kinds");
        let location = diagnostic.location.as_ref().unwrap();
        assert_eq!(location.path, std::path::Path::new("test.reqif"));
        let start = bad.find(">AD</ATTRIBUTE-DEFINITION-REAL-REF>").unwrap() + 1;
        assert_eq!(location.span, Some(start..start + "AD".len()));
        let definition_start = definitions
            .find("[[reqif.content.spec_types.spec_object_types.attributes]]")
            .unwrap();
        let definition_end = definitions.find("[[reqif.content.spec_objects]]").unwrap();
        assert!(diagnostic.related.iter().any(|location| {
            location.path == std::path::Path::new("definitions.toml")
                && location
                    .span
                    .as_ref()
                    .is_some_and(|span| (definition_start..definition_end).contains(&span.start))
        }));
    }
}

#[test]
fn primitive_defaults_optional_attributes_and_scalar_validation() {
    let xml = output(&primitive_document());
    for (kind, value) in [
        ("STRING", "a&amp;b"),
        ("BOOLEAN", "0"),
        ("INTEGER", "-7"),
        ("REAL", "1.5E+2"),
        ("DATE", "2026-09-08T00:00:00Z"),
    ] {
        let opening = format!(
            "<ATTRIBUTE-DEFINITION-{kind} IDENTIFIER=\"AD-{}\"",
            kind.to_lowercase()
        );
        let start = xml.find(&opening).unwrap();
        let end = start + xml[start..].find('>').unwrap();
        let default = format!(
            "<DEFAULT-VALUE><ATTRIBUTE-VALUE-{kind} THE-VALUE=\"{value}\"><DEFINITION><ATTRIBUTE-DEFINITION-{kind}-REF>AD-{}</ATTRIBUTE-DEFINITION-{kind}-REF></DEFINITION></ATTRIBUTE-VALUE-{kind}></DEFAULT-VALUE>",
            kind.to_lowercase()
        );
        let mut with_default = xml.clone();
        with_default.insert_str(end + 1, &default);
        with_default.insert_str(end, " IS-EDITABLE=\"false\"");
        let first = store(&with_default);
        let second = store(&output(&first));
        assert_eq!(
            semantics(&first, first.root()),
            semantics(&second, second.root())
        );
    }
    for bad in ["NaN", "INF", "-INF", "1e999"] {
        let xml = xml.replace(
            "THE-VALUE=\"0.00000000000125\"",
            &format!("THE-VALUE=\"{bad}\""),
        );
        assert!(xml.contains(&format!("THE-VALUE=\"{bad}\"")));
        let errors = Store::join(vec![load(source(&xml)).unwrap()])
            .err()
            .unwrap();
        assert!(
            errors.iter().any(|e| e.message.contains("finite")),
            "{errors:?}"
        );
    }
    for (from, to) in [
        ("THE-VALUE=\"true\"", "THE-VALUE=\"maybe\""),
        ("THE-VALUE=\"-42\"", "THE-VALUE=\"1.5\""),
        ("THE-VALUE=\"0.00000000000125\"", "THE-VALUE=\"bad\""),
    ] {
        assert!(load(source(&xml.replace(from, to))).is_err());
    }
    let bad_date = xml.replace("2026-09-08T12:34:56.125+02:30", "2026-02-30T00:00:00Z");
    assert!(Store::join(vec![load(source(&bad_date)).unwrap()]).is_err());
    let missing_endpoint = xml.replace("<SPEC-OBJECT-REF>OTHER", "<SPEC-OBJECT-REF>EXTERNAL");
    assert!(Store::join(vec![load(source(&missing_endpoint)).unwrap()]).is_err());
}

#[test]
fn declaration_bom_and_sequence_order() {
    let base = fixture();
    for prefix in [
        "\u{feff}",
        "<?xml version='1.0' encoding='utf-8' standalone='yes'?>",
        "\u{feff}<?xml version='1.0' encoding='UTF-8'?>",
    ] {
        assert_eq!(
            output(&store(&format!("{prefix}{base}"))),
            output(&store(&base))
        );
    }
    for xml in [
        base.replace("<COMMENT>comment</COMMENT><CREATION-TIME>2026-09-07T00:00:00Z</CREATION-TIME>", "<CREATION-TIME>2026-09-07T00:00:00Z</CREATION-TIME><COMMENT>comment</COMMENT>"),
        base.replace("<DATATYPES>", "<SPEC-RELATIONS/><DATATYPES>"),
        base.replace("<THE-HEADER>", "<CORE-CONTENT><REQ-IF-CONTENT/></CORE-CONTENT><THE-HEADER>"),
        base.replace("<SPEC-OBJECT-TYPE-REF>TYPE</SPEC-OBJECT-TYPE-REF>", ""),
        base.replace("<SPEC-OBJECT-TYPE-REF>TYPE</SPEC-OBJECT-TYPE-REF>", "<SPEC-OBJECT-TYPE-REF>TYPE</SPEC-OBJECT-TYPE-REF><SPEC-OBJECT-TYPE-REF>TYPE</SPEC-OBJECT-TYPE-REF>"),
    ] {
        assert!(load(source(&xml)).is_err(), "accepted {xml}");
    }
}
