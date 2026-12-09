//! ReqIF 1.2 XML exchange for the core's validated datatype and hierarchy profile.
//! XML's fixed header version `1.0` maps to model version `1.2`.
//! Loading builds a resource; `Store::join` remains the semantic boundary.
//! Relation endpoints resolve within the joined batch, not external documents.
//! XHTML uses a conservative block vocabulary, not full XHTML schema validation.
//! Relation-group instances and tool extensions are unsupported.
//! Reference tags must match a concrete subclass of the model association target.
//! For abstract targets, core events do not retain that concrete XML tag for join
//! to cross-check against the resolved node's subtype.

use reqif_core::{
    events::{Event, EventSink, NodeClass, Value},
    loader::ResourceLoader,
    model::kinds::{
        ReqIfAssociationKind as R, ReqIfAttributeKind as A, ReqIfNodeKind as N, ReqIfValueKind as V,
    },
    model::kinds::{ReqIfNonAbstractNodeKind, ReqIfPayloadKind as P},
    source::LoadedSource,
    store::{Diagnostic, NodeId, ResourceBuilder, ResourceStore, Store},
};

use std::{
    io::{self, Write},
    ops::Range,
};

pub const NAMESPACE: &str = "http://www.omg.org/spec/ReqIF/20110401/reqif.xsd";
const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";
const XSI_NS: &str = "http://www.w3.org/2001/XMLSchema-instance";

// XML spellings only: scalar types and association shape come from core.
const NAMES: &[(N, &str)] = &[
    (N::Root, "REQ-IF"),
    (N::Header, "REQ-IF-HEADER"),
    (N::Content, "REQ-IF-CONTENT"),
    (N::DatatypeDefinitionString, "DATATYPE-DEFINITION-STRING"),
    (N::DatatypeDefinitionXhtml, "DATATYPE-DEFINITION-XHTML"),
    (N::AttributeDefinitionXhtml, "ATTRIBUTE-DEFINITION-XHTML"),
    (N::AttributeValueXhtml, "ATTRIBUTE-VALUE-XHTML"),
    (N::DatatypeDefinitionBoolean, "DATATYPE-DEFINITION-BOOLEAN"),
    (N::DatatypeDefinitionInteger, "DATATYPE-DEFINITION-INTEGER"),
    (N::DatatypeDefinitionReal, "DATATYPE-DEFINITION-REAL"),
    (N::DatatypeDefinitionDate, "DATATYPE-DEFINITION-DATE"),
    (
        N::DatatypeDefinitionEnumeration,
        "DATATYPE-DEFINITION-ENUMERATION",
    ),
    (N::EnumValue, "ENUM-VALUE"),
    (N::EmbeddedValue, "EMBEDDED-VALUE"),
    (N::SpecObjectType, "SPEC-OBJECT-TYPE"),
    (N::SpecRelationType, "SPEC-RELATION-TYPE"),
    (N::SpecificationType, "SPECIFICATION-TYPE"),
    (N::RelationGroupType, "RELATION-GROUP-TYPE"),
    (N::AttributeDefinitionString, "ATTRIBUTE-DEFINITION-STRING"),
    (
        N::AttributeDefinitionBoolean,
        "ATTRIBUTE-DEFINITION-BOOLEAN",
    ),
    (
        N::AttributeDefinitionInteger,
        "ATTRIBUTE-DEFINITION-INTEGER",
    ),
    (N::AttributeDefinitionReal, "ATTRIBUTE-DEFINITION-REAL"),
    (N::AttributeDefinitionDate, "ATTRIBUTE-DEFINITION-DATE"),
    (
        N::AttributeDefinitionEnumeration,
        "ATTRIBUTE-DEFINITION-ENUMERATION",
    ),
    (N::SpecObject, "SPEC-OBJECT"),
    (N::SpecRelation, "SPEC-RELATION"),
    (N::Specification, "SPECIFICATION"),
    (N::SpecHierarchy, "SPEC-HIERARCHY"),
    (N::AttributeValueString, "ATTRIBUTE-VALUE-STRING"),
    (N::AttributeValueBoolean, "ATTRIBUTE-VALUE-BOOLEAN"),
    (N::AttributeValueInteger, "ATTRIBUTE-VALUE-INTEGER"),
    (N::AttributeValueReal, "ATTRIBUTE-VALUE-REAL"),
    (N::AttributeValueDate, "ATTRIBUTE-VALUE-DATE"),
    (N::AttributeValueEnumeration, "ATTRIBUTE-VALUE-ENUMERATION"),
    (N::AlternativeId, "ALTERNATIVE-ID"),
];
const ATTRS: &[(A, &str)] = &[
    (A::Identifier, "IDENTIFIER"),
    (A::Lang, "xml:lang"),
    (A::Description, "DESC"),
    (A::LastChange, "LAST-CHANGE"),
    (A::LongName, "LONG-NAME"),
    (A::MaxLength, "MAX-LENGTH"),
    (A::Min, "MIN"),
    (A::Max, "MAX"),
    (A::Accuracy, "ACCURACY"),
    (A::MultiValued, "MULTI-VALUED"),
    (A::Key, "KEY"),
    (A::OtherContent, "OTHER-CONTENT"),
    (A::IsEditable, "IS-EDITABLE"),
    (A::IsSimplified, "IS-SIMPLIFIED"),
    (A::IsTableInternal, "IS-TABLE-INTERNAL"),
    (A::TheValue, "THE-VALUE"),
    (A::Comment, "COMMENT"),
    (A::CreationTime, "CREATION-TIME"),
    (A::RepositoryId, "REPOSITORY-ID"),
    (A::ReqIfToolId, "REQ-IF-TOOL-ID"),
    (A::ReqIfVersion, "REQ-IF-VERSION"),
    (A::SourceToolId, "SOURCE-TOOL-ID"),
    (A::Title, "TITLE"),
];
const ROLES: &[(R, &str)] = &[
    (R::Header, "THE-HEADER"),
    (R::Content, "CORE-CONTENT"),
    (R::Datatypes, "DATATYPES"),
    (R::SpecifiedValues, "SPECIFIED-VALUES"),
    (R::Properties, "PROPERTIES"),
    (R::SpecTypes, "SPEC-TYPES"),
    (R::SpecObjects, "SPEC-OBJECTS"),
    (R::SpecRelations, "SPEC-RELATIONS"),
    (R::Specifications, "SPECIFICATIONS"),
    (R::AlternativeId, "ALTERNATIVE-ID"),
    (R::SpecAttributes, "SPEC-ATTRIBUTES"),
    (R::DefaultValue, "DEFAULT-VALUE"),
    (R::Values, "VALUES"),
    (R::Type, "TYPE"),
    (R::Definition, "DEFINITION"),
    (R::TheValue, "THE-VALUE"),
    (R::OriginalValue, "THE-ORIGINAL-VALUE"),
    (R::Source, "SOURCE"),
    (R::Target, "TARGET"),
    (R::Children, "CHILDREN"),
    (R::EditableAttributes, "EDITABLE-ATTS"),
    (R::Object, "OBJECT"),
];
fn name(kind: N) -> Option<&'static str> {
    NAMES.iter().find(|x| x.0 == kind).map(|x| x.1)
}
fn header_element(kind: N, attr: A) -> bool {
    kind == N::Header && attr != A::Identifier
}
fn xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
}
fn trim_xml_id(text: &str) -> &str {
    // XML Schema collapses ID and IDREF whitespace; any interior whitespace
    // still makes an NCName invalid, so only boundary whitespace can be accepted.
    text.trim_matches([' ', '\t', '\r', '\n'])
}
fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}
fn escaped(text: &str) -> String {
    // Numeric whitespace references avoid XML attribute and line-end normalization.
    quick_xml::escape::escape(text)
        .replace('\t', "&#9;")
        .replace('\n', "&#10;")
        .replace('\r', "&#13;")
}

/// Writes UTF-8 ReqIF XML with two-space indentation and a trailing newline.
/// Text values stay inline so formatting does not change their content.
/// Invalid XML data is reported as
/// `InvalidData`; I/O errors are propagated. Data is preflighted before writing,
/// but an I/O failure can still leave partial output. The writer is not flushed.
pub fn write(store: &Store, mut writer: impl Write) -> io::Result<()> {
    for (_, node) in store.nodes() {
        if node.kind() == N::XhtmlContent {
            if node.payloads().len() != 1 || node.payloads()[0].kind != P::Xhtml {
                return Err(invalid("unsupported XHTML payload"));
            }
            let payload = &node.payloads()[0].content;
            if reqif_core::store::normalize_xhtml(payload).map_err(invalid)? != *payload {
                return Err(invalid("XHTML payload is not normalized"));
            }
            continue;
        }
        if name(node.kind()).is_none() || !node.payloads().is_empty() {
            return Err(invalid("unsupported XML node or payload"));
        }
        for attr in node.attributes() {
            if !ATTRS.iter().any(|x| x.0 == attr.kind) {
                return Err(invalid("unsupported XML attribute"));
            }
            if let Some(text) = attr.value.as_str()
                && !text.chars().all(xml_char)
            {
                return Err(invalid("invalid XML 1.0 character"));
            }
            if attr.kind == A::ReqIfVersion && attr.value.as_str() != Some("1.2") {
                return Err(invalid("unsupported model version"));
            }
        }
        for role in node
            .children()
            .iter()
            .map(|c| c.role)
            .chain(node.references().iter().map(|r| r.role))
        {
            if !ROLES.iter().any(|x| x.0 == role) {
                return Err(invalid("unsupported XML association"));
            }
        }
    }
    writer.write_all(b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n")?;
    write_node(store, store.root(), &mut writer, 0)
}

fn write_node(store: &Store, id: NodeId, out: &mut impl Write, indent: usize) -> io::Result<()> {
    let node = store.node(id).expect("store handle");
    if node.kind() == N::XhtmlContent {
        return writeln!(out, "{:indent$}{}", "", node.payloads()[0].content);
    }
    let tag = name(node.kind()).ok_or_else(|| invalid("unsupported node"))?;
    write!(out, "{:indent$}<{tag}", "")?;
    if node.kind() == N::Root {
        write!(out, " xmlns=\"{NAMESPACE}\"")?;
    }
    for &(attr, spelling) in ATTRS {
        if header_element(node.kind(), attr) {
            continue;
        }
        if let Some(value) = node.attribute(attr) {
            let text = match value {
                Value::String(s) | Value::DateTime(s) => s.to_string(),
                Value::Integer(n) => n.to_string(),
                Value::Boolean(b) => b.to_string(),
                Value::Float(n) => n.to_string(),
            };
            write!(out, " {spelling}=\"{}\"", escaped(&text))?;
        }
    }
    if node.kind() != N::Header && node.children().is_empty() && node.references().is_empty() {
        return writeln!(out, "/>");
    }
    writeln!(out, ">")?;
    if node.kind() == N::Header {
        for &(attr, spelling) in ATTRS {
            if header_element(node.kind(), attr)
                && let Some(text) = node.string(attr)
            {
                let text = if attr == A::ReqIfVersion { "1.0" } else { text };
                writeln!(
                    out,
                    "{:width$}<{spelling}>{}</{spelling}>",
                    "",
                    escaped(text),
                    width = indent + 2
                )?;
            }
        }
    }
    for &(role, wrapper) in ROLES {
        let children: Vec<_> = node.children().iter().filter(|c| c.role == role).collect();
        let refs: Vec<_> = node
            .references()
            .iter()
            .filter(|r| r.role == role)
            .collect();
        if children.is_empty() && refs.is_empty() {
            continue;
        }
        writeln!(out, "{:width$}<{wrapper}>", "", width = indent + 2)?;
        for child in children {
            write_node(store, child.node, out, indent + 4)?;
        }
        for reference in refs {
            let target = node
                .kind()
                .association(role)
                .expect("validated association")
                .target;
            // Abstract targets are an XSD choice of concrete reference tags.
            let target = if target.is_abstract() {
                store
                    .node(reference.resolved.expect("validated reference"))
                    .expect("store handle")
                    .kind()
            } else {
                target
            };
            let target_tag = name(target).ok_or_else(|| invalid("unsupported reference"))?;
            writeln!(
                out,
                "{:width$}<{target_tag}-REF>{}</{target_tag}-REF>",
                "",
                escaped(&reference.identifier),
                width = indent + 4
            )?;
        }
        writeln!(out, "{:width$}</{wrapper}>", "", width = indent + 2)?;
    }
    writeln!(out, "{:indent$}</{tag}>", "")
}

pub struct XmlLoader;
impl ResourceLoader for XmlLoader {
    fn load(&self, source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
        load(source)
    }
}
pub fn load(source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
    let mut builder = ResourceBuilder::new(source.clone());
    emit(&source, &mut builder)?;
    builder.finish()
}

/// Emits generic events from a namespace-aware XML syntax tree. DTDs are disabled.
/// Syntax positions refer to original UTF-8 bytes, not decoded entity lengths.
pub fn emit(source: &LoadedSource, sink: &mut impl EventSink) -> Result<(), Vec<Diagnostic>> {
    let frontend = Frontend { source };
    if let Some((offset, c)) = source.buffer().char_indices().find(|&(_, c)| !xml_char(c)) {
        return Err(vec![
            frontend.error(offset..offset + c.len_utf8(), "invalid XML 1.0 character"),
        ]);
    }
    let doc = roxmltree::Document::parse(source.buffer()).map_err(|e| {
        let pos = e.pos();
        let offset = source
            .buffer()
            .split_inclusive('\n')
            .take(pos.row.saturating_sub(1) as usize)
            .map(str::len)
            .sum::<usize>();
        let col = source.buffer()[offset..]
            .char_indices()
            .nth(pos.col.saturating_sub(1) as usize)
            .map_or(source.buffer().len() - offset, |x| x.0);
        vec![frontend.error(offset + col..offset + col, e.to_string())]
    })?;
    // roxmltree validates declaration syntax but does not check its values.
    let declaration = source
        .buffer()
        .strip_prefix('\u{feff}')
        .unwrap_or(source.buffer());
    let bom_len = source.buffer().len() - declaration.len();
    let mut reader = quick_xml::Reader::from_str(declaration);
    if let Ok(quick_xml::events::Event::Decl(decl)) = reader.read_event() {
        let valid = decl.version().is_ok_and(|v| v.as_ref() == b"1.0")
            && decl
                .encoding()
                .is_none_or(|e| e.is_ok_and(|v| v.eq_ignore_ascii_case(b"UTF-8")))
            && decl
                .standalone()
                .is_none_or(|s| s.is_ok_and(|v| matches!(v.as_ref(), b"yes" | b"no")));
        if !valid {
            return Err(vec![frontend.error(
                bom_len..bom_len + reader.buffer_position() as usize,
                "expected XML 1.0 declaration with UTF-8 encoding",
            )]);
        }
    }
    frontend.no_text(doc.root()).map_err(|e| vec![e])?;
    frontend
        .node(doc.root_element(), N::Root, None, sink)
        .map_err(|e| vec![e])
}
struct Frontend<'a> {
    source: &'a LoadedSource,
}
impl Frontend<'_> {
    fn error(&self, span: Range<usize>, message: impl Into<String>) -> Diagnostic {
        Diagnostic::at(self.source.path(), Some(span), message)
    }
    fn check(&self, node: roxmltree::Node<'_, '_>, tag: &str) -> Result<(), Diagnostic> {
        if node.tag_name().namespace() != Some(NAMESPACE) || node.tag_name().name() != tag {
            return Err(self.error(
                node.range(),
                format!("expected ReqIF element {tag}, found unknown or unsupported element"),
            ));
        }
        Ok(())
    }
    fn container(&self, node: roxmltree::Node<'_, '_>) -> Result<(), Diagnostic> {
        if let Some(a) = node.attributes().next() {
            return Err(self.error(a.range(), "unknown attribute on XML wrapper"));
        }
        self.no_text(node)
    }
    fn no_text(&self, node: roxmltree::Node<'_, '_>) -> Result<(), Diagnostic> {
        for child in node.children() {
            if child.is_pi()
                || (child.is_text()
                    && !child
                        .text()
                        .unwrap_or("")
                        .chars()
                        .all(|c| matches!(c, ' ' | '\t' | '\r' | '\n')))
            {
                return Err(self.error(child.range(), "unexpected XML content"));
            }
        }
        Ok(())
    }
    fn text(&self, node: roxmltree::Node<'_, '_>) -> Result<(String, Range<usize>), Diagnostic> {
        if node.attributes().len() != 0 || node.children().any(|n| n.is_element() || n.is_pi()) {
            return Err(self.error(node.range(), "unexpected field in text element"));
        }
        let mut text = String::new();
        let mut span = None::<Range<usize>>;
        for n in node.children().filter(|n| n.is_text()) {
            if !n.text().unwrap_or("").chars().all(xml_char) {
                return Err(self.error(n.range(), "invalid XML 1.0 character"));
            }
            text.push_str(n.text().unwrap_or(""));
            span = Some(span.map_or(n.range(), |s| s.start..n.range().end));
        }
        Ok((text, span.unwrap_or(node.range())))
    }
    fn scalar(
        &self,
        kind: N,
        attr: A,
        text: &str,
        span: Range<usize>,
        sink: &mut impl EventSink,
    ) -> Result<(), Diagnostic> {
        let spec = kind
            .attribute(attr)
            .ok_or_else(|| self.error(span.clone(), "unknown attribute for node"))?;
        let bad = || self.error(span.clone(), "invalid XML scalar");
        if !text.chars().all(xml_char) {
            return Err(bad());
        }
        let value = match spec.datatype {
            V::String if attr == A::Identifier && kind != N::AlternativeId => {
                Value::String(trim_xml_id(text).into())
            }
            V::String => Value::String(text.into()),
            V::DateTime => Value::DateTime(text.trim_matches([' ', '\t', '\r', '\n']).into()),
            V::Integer => Value::Integer(
                text.trim_matches([' ', '\t', '\r', '\n'])
                    .parse()
                    .map_err(|_| bad())?,
            ),
            V::Boolean => Value::Boolean(match text.trim_matches([' ', '\t', '\r', '\n']) {
                "true" | "1" => true,
                "false" | "0" => false,
                _ => return Err(bad()),
            }),
            V::Float => Value::Float(
                text.trim_matches([' ', '\t', '\r', '\n'])
                    .parse()
                    .map_err(|_| bad())?,
            ),
        };
        sink.emit(Event::Attribute { kind: attr, value }, span)
    }
    fn node(
        &self,
        node: roxmltree::Node<'_, '_>,
        kind: N,
        role: Option<R>,
        sink: &mut impl EventSink,
    ) -> Result<(), Diagnostic> {
        self.check(node, name(kind).expect("bound kind"))?;
        self.no_text(node)?;
        let concrete_kind = kind.try_into().map_err(|_| {
            self.error(
                node.range(),
                "XML node names cannot identify abstract kinds",
            )
        })?;
        sink.emit(
            Event::BeginNode {
                class: NodeClass::Concrete(concrete_kind),
                role,
            },
            node.range(),
        )?;
        for a in node.attributes() {
            if kind == N::Root && a.namespace() == Some(XSI_NS) && a.name() == "schemaLocation" {
                // This hint is not model data and is never resolved.
                continue;
            }
            let attr = ATTRS
                .iter()
                .find(|&&(attr, spelling)| {
                    !header_element(kind, attr)
                        && if attr == A::Lang {
                            a.namespace() == Some(XML_NS) && a.name() == "lang"
                        } else {
                            a.namespace().is_none() && a.name() == spelling
                        }
                })
                .map(|x| x.0)
                .ok_or_else(|| self.error(a.range(), "unknown XML attribute"))?;
            self.scalar(kind, attr, a.value(), a.range_value(), sink)?;
        }
        let mut seen = Vec::new();
        let mut last_order = None;
        for child in node.children().filter(|n| n.is_element()) {
            let spelling = child.tag_name().name();
            self.check(child, spelling)?;
            if seen.contains(&spelling) {
                return Err(self.error(child.range(), "duplicate XML field"));
            }
            seen.push(spelling);
            if kind == N::Header {
                let (order, &(attr, _)) = ATTRS
                    .iter()
                    .enumerate()
                    .find(|(_, x)| x.1 == spelling && header_element(kind, x.0))
                    .ok_or_else(|| self.error(child.range(), "unknown header field"))?;
                if last_order.is_some_and(|last| order < last) {
                    return Err(self.error(child.range(), "incorrect header element order"));
                }
                last_order = Some(order);
                let (text, span) = self.text(child)?;
                let text = if attr == A::ReqIfVersion {
                    if text != "1.0" {
                        return Err(self.error(span, "XML REQ-IF-VERSION must be 1.0"));
                    }
                    "1.2"
                } else {
                    &text
                };
                self.scalar(kind, attr, text, span, sink)?;
                continue;
            }
            let (order, &(role, _)) = ROLES
                .iter()
                .enumerate()
                .find(|(_, x)| x.1 == spelling)
                .ok_or_else(|| self.error(child.range(), "unknown or unsupported XML wrapper"))?;
            if matches!(kind, N::Root | N::Content) {
                if last_order.is_some_and(|last| order < last) {
                    return Err(self.error(child.range(), "incorrect XML wrapper order"));
                }
                last_order = Some(order);
            }
            let spec = kind
                .association(role)
                .ok_or_else(|| self.error(child.range(), "unknown association for node"))?;
            self.container(child)?;
            let items: Vec<_> = child.children().filter(|n| n.is_element()).collect();
            if spec.association_type.is_composite() && spec.target == N::XhtmlContent {
                if items.len() != 1 {
                    return Err(self.error(child.range(), "XHTML requires exactly one block"));
                }
                let item = items[0];
                let content = reqif_core::store::serialize_xhtml(item)
                    .map_err(|e| self.error(item.range(), e))?;
                sink.emit(
                    Event::BeginNode {
                        class: NodeClass::Concrete(
                            ReqIfNonAbstractNodeKind::new(N::XhtmlContent).expect("concrete kind"),
                        ),
                        role: Some(role),
                    },
                    child.range(),
                )?;
                sink.emit(
                    Event::Payload {
                        kind: P::Xhtml,
                        content: &content,
                    },
                    item.range(),
                )?;
                sink.emit(Event::EndNode, child.range())?;
                continue;
            }
            if items.len() < spec.cardinality.min_occurs()
                || spec
                    .cardinality
                    .max_occurs()
                    .is_some_and(|max| items.len() > max)
            {
                return Err(self.error(
                    child.range(),
                    "XML wrapper violates association cardinality",
                ));
            }
            if !spec.association_type.is_composite() {
                for item in items {
                    let target = item
                        .tag_name()
                        .name()
                        .strip_suffix("-REF")
                        .and_then(|tag| NAMES.iter().find(|x| x.1 == tag))
                        .filter(|(kind, _)| !kind.is_abstract() && kind.is_a(spec.target))
                        .ok_or_else(|| {
                            self.error(item.range(), "wrong or unsupported reference target")
                        })?;
                    self.check(item, &format!("{}-REF", target.1))?;
                    let (identifier, span) = self.text(item)?;
                    sink.emit(
                        Event::Reference {
                            role,
                            identifier: trim_xml_id(&identifier),
                        },
                        span,
                    )?;
                }
            } else {
                for item in items {
                    let target = NAMES
                        .iter()
                        .find(|x| x.1 == item.tag_name().name())
                        .map(|x| x.0)
                        .ok_or_else(|| {
                            self.error(item.range(), "unknown or unsupported XML node")
                        })?;
                    let Ok(target_kind) = target.try_into() else {
                        return Err(self.error(item.range(), "wrong child kind for XML wrapper"));
                    };
                    if !kind.contains(role, target_kind) {
                        return Err(self.error(item.range(), "wrong child kind for XML wrapper"));
                    }
                    self.node(item, target, Some(role), sink)?;
                }
            }
        }
        if kind == N::Root && (!seen.contains(&"THE-HEADER") || !seen.contains(&"CORE-CONTENT")) {
            return Err(self.error(node.range(), "missing document wrapper"));
        }
        sink.emit(Event::EndNode, node.range())
    }
}
