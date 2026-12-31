//! Generic, spanned authoring syntax shared by compact TOML and Rust.
//! These records are syntax, not a second ReqIF structural schema.
use crate::events::Value;
use std::ops::Range;

#[derive(Clone, Debug, PartialEq)]
pub struct AuthoringValue {
    pub kind: AuthoringValueKind,
    pub span: Range<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AuthoringValueKind {
    Scalar(Value<'static>),
    Array(Vec<AuthoringValue>),
    Table(Vec<(String, AuthoringValue)>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Declaration {
    /// `annotation-use` carries string `path` and `item`, and `target` as a
    /// string or array of strings, plus optional string `locator` and `error`.
    /// `declaration-use` similarly carries `path`, `item`, and `fields`.
    /// Deferred frontend errors are reported at the `error` value's span when
    /// available. Unregistered paths and their deferred errors are ignored.
    pub family: String,
    pub value: AuthoringValue,
    /// Lexical inline-module path for optional source-structure generation.
    pub modules: Vec<String>,
}

#[derive(Default, Debug)]
pub struct AuthoringResource {
    pub declarations: Vec<Declaration>,
    pub modules: Vec<SourceModule>,
    pub source: Option<SourceResource>,
    pub source_hierarchy: Option<SourceHierarchy>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceModule {
    pub path: Vec<String>,
    pub span: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceResource {
    pub package: String,
    pub kind: SourceResourceKind,
    pub path: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceResourceKind {
    Rust,
    Toml,
    Yaml,
    Markdown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceHierarchy {
    pub name: String,
}

struct Annotation {
    profile: String,
    targets: Vec<AnnotationTarget>,
    item: String,
    locator: String,
    modules: Vec<String>,
    span: Range<usize>,
}

struct AnnotationTarget {
    id: String,
    span: Range<usize>,
}

use crate::{
    events::{Event, NodeClass},
    model::{
        ReqIfAssociationKind as AssociationKind, ReqIfAttributeKind as AttributeKind,
        ReqIfNodeKind as NodeKind, ReqIfNonAbstractNodeKind, ReqIfPayloadKind,
        ReqIfValueKind as ValueKind,
    },
    source::LoadedSource,
    store::{Diagnostic, Location, ResourceBuilder, ResourceStore},
};
use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap},
};

const EPOCH: &str = "1970-01-01T00:00:00Z";
type Fields<'a> = BTreeMap<&'a str, &'a AuthoringValue>;

/// Locate an original UTF-8 source span without filesystem access. Paths depend
/// on the caller's original source name; only URI unreserved bytes and `/` remain literal.
pub fn source_locator(source: &LoadedSource, span: Range<usize>) -> Result<String, Diagnostic> {
    use std::fmt::Write;
    if source.buffer().get(span.clone()).is_none() {
        return Err(Diagnostic::at(
            source.path(),
            Some(span),
            "invalid source span",
        ));
    }
    let (line, column) = source.line_column(span.start);
    let mut locator = String::from("reqif-source:");
    encode_locator_component(
        &mut locator,
        source.locator_path().as_os_str().as_encoded_bytes(),
        b"/",
    );
    write!(locator, "#L{line}:C{column}").unwrap();
    Ok(locator)
}

/// Add source provenance to a direct declaration when its model kind supports
/// `AlternativeId`. An explicit author-provided locator always wins.
pub fn add_source_locator(
    source: &LoadedSource,
    declaration: &mut Declaration,
) -> Result<(), Diagnostic> {
    if declaration_kind(source, declaration)
        .is_ok_and(|kind| kind.association(AssociationKind::AlternativeId).is_some())
    {
        let span = declaration.value.span.clone();
        if let AuthoringValueKind::Table(fields) = &mut declaration.value.kind
            && !fields.iter().any(|(key, _)| key == "alternative_id")
        {
            fields.push((
                "alternative_id".into(),
                string(source_locator(source, span.clone())?, span),
            ));
        }
    }
    Ok(())
}

/// Locate a Rust item by its lexical item path. Unlike source spans and paths,
/// this remains stable when unrelated lines are edited or the file moves.
pub fn rust_item_locator(item: &str) -> String {
    let mut locator = String::from("reqif-rust:");
    encode_locator_component(&mut locator, item.as_bytes(), b":");
    locator
}

fn encode_locator_component(locator: &mut String, bytes: &[u8], extra: &[u8]) {
    use std::fmt::Write;
    for byte in bytes {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(byte) || extra.contains(byte) {
            locator.push(char::from(*byte));
        } else {
            write!(locator, "%{byte:02X}").unwrap();
        }
    }
}

fn error(source: &LoadedSource, value: &AuthoringValue, message: impl Into<String>) -> Diagnostic {
    Diagnostic::at(source.path(), Some(value.span.clone()), message)
}

fn span_or_site(value: &AuthoringValue, site: &AuthoringValue) -> Range<usize> {
    if value.span.is_empty() {
        return site.span.clone();
    }
    value.span.clone()
}

fn table<'a>(source: &LoadedSource, value: &'a AuthoringValue) -> Result<Fields<'a>, Diagnostic> {
    let AuthoringValueKind::Table(entries) = &value.kind else {
        return Err(error(source, value, "expected authoring table"));
    };
    let mut fields = BTreeMap::new();
    for (key, value) in entries {
        if fields.insert(key.as_str(), value).is_some() {
            return Err(error(
                source,
                value,
                format!("duplicate authoring key {key:?}"),
            ));
        }
    }
    Ok(fields)
}

fn text<'a>(source: &LoadedSource, value: &'a AuthoringValue) -> Result<&'a str, Diagnostic> {
    match &value.kind {
        AuthoringValueKind::Scalar(Value::String(s)) => Ok(s),
        _ => Err(error(source, value, "expected string")),
    }
}

fn required<'a>(
    source: &LoadedSource,
    value: &AuthoringValue,
    fields: &Fields<'a>,
    key: &str,
) -> Result<&'a AuthoringValue, Diagnostic> {
    fields
        .get(key)
        .copied()
        .ok_or_else(|| error(source, value, format!("missing authoring field {key:?}")))
}

fn alternative_identifier<'a>(
    source: &LoadedSource,
    value: &'a AuthoringValue,
) -> Result<&'a AuthoringValue, Diagnostic> {
    if !matches!(value.kind, AuthoringValueKind::Table(_)) {
        return Ok(value);
    }
    let fields = table(source, value)?;
    for (&key, &field) in &fields {
        if key != "identifier" {
            return Err(error(source, field, "unknown alternative_id field"));
        }
    }
    required(source, value, &fields, "identifier")
}

fn array<'a>(
    source: &LoadedSource,
    value: &'a AuthoringValue,
) -> Result<&'a [AuthoringValue], Diagnostic> {
    match &value.kind {
        AuthoringValueKind::Array(items) => Ok(items),
        _ => Err(error(source, value, "expected array")),
    }
}

fn scalar(value: Value<'static>, span: Range<usize>) -> AuthoringValue {
    AuthoringValue {
        kind: AuthoringValueKind::Scalar(value),
        span,
    }
}
fn string(value: impl Into<String>, span: Range<usize>) -> AuthoringValue {
    scalar(Value::String(value.into().into()), span)
}

// Only spelling is adapter policy; scalar types and legal properties are model metadata.
fn spelling(name: impl std::fmt::Debug) -> String {
    let name = format!("{name:?}");
    let mut result = String::new();
    for (i, c) in name.chars().enumerate() {
        if i > 0 && c.is_ascii_uppercase() {
            result.push('_');
        }
        result.push(c.to_ascii_lowercase());
    }
    result
}

fn select(
    base: NodeKind,
    role: AssociationKind,
    target: NodeKind,
) -> Option<ReqIfNonAbstractNodeKind> {
    NodeKind::concrete().find(|kind| {
        kind.is_a(base)
            && kind
                .association(role)
                .is_some_and(|s| target.is_a(s.target))
    })
}

/// Returns the model kind selected by a generic declaration's authoring family.
/// Attribute definitions remain abstract until their datatype is resolved at join.
pub fn declaration_kind(
    source: &LoadedSource,
    declaration: &Declaration,
) -> Result<NodeClass, Diagnostic> {
    family(source, declaration)
}

fn family(source: &LoadedSource, declaration: &Declaration) -> Result<NodeClass, Diagnostic> {
    let kind = match declaration.family.as_str() {
        "datatype" => {
            let fields = table(source, &declaration.value)?;
            let value = required(source, &declaration.value, &fields, "kind")?;
            match text(source, value)? {
                "string" => NodeKind::DatatypeDefinitionString,
                "xhtml" => NodeKind::DatatypeDefinitionXhtml,
                "boolean" => NodeKind::DatatypeDefinitionBoolean,
                "integer" => NodeKind::DatatypeDefinitionInteger,
                "real" => NodeKind::DatatypeDefinitionReal,
                "date" => NodeKind::DatatypeDefinitionDate,
                "enumeration" => NodeKind::DatatypeDefinitionEnumeration,
                other => {
                    return Err(error(
                        source,
                        value,
                        format!("unsupported authoring datatype {other:?}"),
                    ));
                }
            }
        }
        "attribute-definition" => NodeKind::AttributeDefinition,
        "spec-object-type" => NodeKind::SpecObjectType,
        "specification-type" => NodeKind::SpecificationType,
        "spec-relation-type" => NodeKind::SpecRelationType,
        "relation-group-type" => NodeKind::RelationGroupType,
        "spec-object" => NodeKind::SpecObject,
        "specification" => NodeKind::Specification,
        "spec-hierarchy" => NodeKind::SpecHierarchy,
        "spec-relation" => NodeKind::SpecRelation,
        other => {
            return Err(error(
                source,
                &declaration.value,
                format!("unsupported authoring family {other:?}"),
            ));
        }
    };
    if kind == NodeKind::AttributeDefinition {
        Ok(NodeClass::UnresolvedAttributeDefinition)
    } else {
        Ok(NodeClass::Concrete(
            ReqIfNonAbstractNodeKind::new(kind).expect("authoring family must be concrete"),
        ))
    }
}

struct Resolver {
    sources: Vec<LoadedSource>,
    declarations: Vec<(usize, Declaration)>,
    ids: BTreeMap<String, (NodeKind, Location)>,
    indices: BTreeMap<String, usize>,
    defaults: BTreeMap<String, (usize, AuthoringValue)>,
    keys: BTreeMap<String, BTreeMap<String, String>>,
    // Generated syntax can combine annotation-site values with profile literals.
    origins: BTreeMap<(String, String), (usize, AuthoringValue)>,
    hierarchy_origins: BTreeMap<(String, String), (usize, AuthoringValue)>,
}

impl Resolver {
    fn emit(
        &self,
        builder: &mut ResourceBuilder,
        resource: usize,
        value: &AuthoringValue,
        event: Event<'_>,
    ) -> Result<(), Diagnostic> {
        builder.emit_from(&self.sources[resource], event, value.span.clone())
    }

    fn attribute(
        &self,
        builder: &mut ResourceBuilder,
        resource: usize,
        value: &AuthoringValue,
        kind: NodeKind,
        attr: AttributeKind,
    ) -> Result<(), Diagnostic> {
        let source = &self.sources[resource];
        let spec = kind.attribute(attr).ok_or_else(|| {
            error(
                source,
                value,
                format!("unsupported attribute {attr:?} on {kind:?}"),
            )
        })?;
        let AuthoringValueKind::Scalar(mut scalar) = value.kind.clone() else {
            return Err(error(source, value, "expected scalar attribute"));
        };
        if spec.datatype == ValueKind::DateTime
            && let Value::String(s) = scalar
        {
            scalar = Value::DateTime(s);
        }
        if spec.datatype == ValueKind::Float
            && let Value::Integer(n) = scalar
        {
            scalar = Value::Float(n as f64);
        }
        self.emit(
            builder,
            resource,
            value,
            Event::Attribute {
                kind: attr,
                value: scalar,
            },
        )
    }

    fn default_attribute(
        &self,
        builder: &mut ResourceBuilder,
        resource: usize,
        at: &AuthoringValue,
        kind: NodeKind,
        attr: AttributeKind,
        fallback: Value<'static>,
    ) -> Result<(), Diagnostic> {
        if let Some((r, value)) = self.defaults.get(&spelling(attr)) {
            self.attribute(builder, *r, value, kind, attr)
        } else {
            self.attribute(
                builder,
                resource,
                &scalar(fallback, at.span.clone()),
                kind,
                attr,
            )
        }
    }

    fn definition_kind(&self, id: &str) -> Result<ReqIfNonAbstractNodeKind, Diagnostic> {
        let (r, declaration) = &self.declarations[self.indices[id]];
        let source = &self.sources[*r];
        let fields = table(source, &declaration.value)?;
        let dt = required(source, &declaration.value, &fields, "datatype")?;
        let name = text(source, dt)?;
        self.ids
            .get(name)
            .and_then(|(k, _)| crate::model::attribute_definition_kind(*k))
            .ok_or_else(|| error(source, dt, format!("missing or wrong datatype {name:?}")))
    }

    fn value(
        &self,
        builder: &mut ResourceBuilder,
        r: usize,
        value: &AuthoringValue,
        definition: &str,
    ) -> Result<(), Diagnostic> {
        let def_kind = self.definition_kind(definition)?;
        let kind = select(
            NodeKind::AttributeValue,
            AssociationKind::Definition,
            def_kind.kind(),
        )
        .ok_or_else(|| error(&self.sources[r], value, "unsupported value family"))?;
        self.emit(
            builder,
            r,
            value,
            Event::BeginNode {
                class: NodeClass::Concrete(kind),
                role: Some(AssociationKind::Values),
            },
        )?;
        self.emit(
            builder,
            r,
            value,
            Event::Reference {
                role: AssociationKind::Definition,
                identifier: definition,
            },
        )?;
        if kind.kind() == NodeKind::AttributeValueXhtml {
            let content = text(&self.sources[r], value)?;
            self.emit(
                builder,
                r,
                value,
                Event::BeginNode {
                    class: NodeClass::Concrete(
                        ReqIfNonAbstractNodeKind::new(NodeKind::XhtmlContent)
                            .expect("concrete kind"),
                    ),
                    role: Some(AssociationKind::TheValue),
                },
            )?;
            self.emit(
                builder,
                r,
                value,
                Event::Payload {
                    kind: ReqIfPayloadKind::Xhtml,
                    content,
                },
            )?;
            self.emit(builder, r, value, Event::EndNode)?;
        } else if kind.kind() == NodeKind::AttributeValueEnumeration {
            for entry in array(&self.sources[r], value)? {
                self.emit(
                    builder,
                    r,
                    entry,
                    Event::Reference {
                        role: AssociationKind::Values,
                        identifier: text(&self.sources[r], entry)?,
                    },
                )?;
            }
        } else {
            self.attribute(builder, r, value, kind.into(), AttributeKind::TheValue)?;
        }
        self.emit(builder, r, value, Event::EndNode)
    }

    fn enumeration_literal(
        &self,
        builder: &mut ResourceBuilder,
        r: usize,
        value: &AuthoringValue,
    ) -> Result<(), Diagnostic> {
        let source = &self.sources[r];
        let fields = table(source, value)?;
        let id = required(source, value, &fields, "id")?;
        text(source, id)?;
        let key = required(source, value, &fields, "key")?;
        let other_content = required(source, value, &fields, "other_content")?;

        self.emit(
            builder,
            r,
            value,
            Event::BeginNode {
                class: NodeClass::Concrete(
                    ReqIfNonAbstractNodeKind::new(NodeKind::EnumValue).expect("concrete kind"),
                ),
                role: Some(AssociationKind::SpecifiedValues),
            },
        )?;
        for (name, field) in &fields {
            if *name == "id" {
                self.attribute(
                    builder,
                    r,
                    field,
                    NodeKind::EnumValue,
                    AttributeKind::Identifier,
                )?;
            } else if matches!(*name, "alternative_id" | "key" | "other_content") {
            } else if let Some(attribute) = NodeKind::EnumValue
                .attributes()
                .find(|attribute| spelling(attribute.kind) == *name)
            {
                self.attribute(builder, r, field, NodeKind::EnumValue, attribute.kind)?;
            } else {
                return Err(error(
                    source,
                    field,
                    format!("unknown enumeration literal field {name:?}"),
                ));
            }
        }
        if !fields.contains_key("last_change") {
            self.default_attribute(
                builder,
                r,
                value,
                NodeKind::EnumValue,
                AttributeKind::LastChange,
                Value::DateTime(EPOCH.into()),
            )?;
        }

        let generated_alternative;
        let alternative = if let Some(alternative) = fields.get("alternative_id") {
            alternative_identifier(source, alternative)?
        } else {
            generated_alternative = string(
                source_locator(source, value.span.clone())?,
                value.span.clone(),
            );
            &generated_alternative
        };
        text(source, alternative)?;
        self.emit(
            builder,
            r,
            value,
            Event::BeginNode {
                class: NodeClass::Concrete(
                    ReqIfNonAbstractNodeKind::new(NodeKind::AlternativeId).expect("concrete kind"),
                ),
                role: Some(AssociationKind::AlternativeId),
            },
        )?;
        self.attribute(
            builder,
            r,
            alternative,
            NodeKind::AlternativeId,
            AttributeKind::Identifier,
        )?;
        self.emit(builder, r, value, Event::EndNode)?;

        self.emit(
            builder,
            r,
            value,
            Event::BeginNode {
                class: NodeClass::Concrete(
                    ReqIfNonAbstractNodeKind::new(NodeKind::EmbeddedValue).expect("concrete kind"),
                ),
                role: Some(AssociationKind::Properties),
            },
        )?;
        self.attribute(builder, r, key, NodeKind::EmbeddedValue, AttributeKind::Key)?;
        self.attribute(
            builder,
            r,
            other_content,
            NodeKind::EmbeddedValue,
            AttributeKind::OtherContent,
        )?;
        self.emit(builder, r, value, Event::EndNode)?;
        self.emit(builder, r, value, Event::EndNode)
    }

    fn hierarchy(
        &self,
        builder: &mut ResourceBuilder,
        r: usize,
        specification: &str,
        path: &[usize],
        value: &AuthoringValue,
        add_locator: bool,
    ) -> Result<(), Diagnostic> {
        let origin_r = match &value.kind {
            AuthoringValueKind::Table(entries) => entries
                .iter()
                .find(|(key, _)| key == "id")
                .and_then(|(_, value)| match &value.kind {
                    AuthoringValueKind::Scalar(Value::String(id)) => self
                        .hierarchy_origins
                        .get(&(id.to_string(), String::new()))
                        .map(|(resource, _)| *resource),
                    _ => None,
                })
                .unwrap_or(r),
            _ => r,
        };
        let source = &self.sources[origin_r];
        let (fields, object_value, explicit_id) = match &value.kind {
            AuthoringValueKind::Scalar(Value::String(_)) => (None, value, None),
            AuthoringValueKind::Table(_) => {
                let fields = table(source, value)?;
                let object = required(source, value, &fields, "object")?;
                text(source, object)?;
                let explicit_id = fields.get("id").copied();
                (Some(fields), object, explicit_id)
            }
            _ => {
                return Err(error(
                    source,
                    value,
                    "specification child must be an object ID string or hierarchy table",
                ));
            }
        };
        let object = text(source, object_value)?;
        let path_text = path
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(".");
        let generated = string(
            if path.len() == 1 {
                stable_id("H", &[specification, &path[0].to_string(), object])
            } else {
                stable_id("H", &[specification, &path_text, object])
            },
            value.span.clone(),
        );
        let identifier = explicit_id.unwrap_or(&generated);
        let hierarchy_id = text(source, identifier)?.to_owned();
        let (node_r, node_value) = self
            .hierarchy_origins
            .get(&(hierarchy_id.clone(), String::new()))
            .map(|(resource, value)| (*resource, value))
            .unwrap_or((r, value));

        self.emit(
            builder,
            node_r,
            node_value,
            Event::BeginNode {
                class: NodeClass::Concrete(
                    ReqIfNonAbstractNodeKind::new(NodeKind::SpecHierarchy).expect("concrete kind"),
                ),
                role: Some(AssociationKind::Children),
            },
        )?;
        let (identifier_r, identifier) = self
            .hierarchy_origins
            .get(&(hierarchy_id.clone(), "id".into()))
            .map(|(resource, value)| (*resource, value))
            .unwrap_or((r, identifier));
        self.attribute(
            builder,
            identifier_r,
            identifier,
            NodeKind::SpecHierarchy,
            AttributeKind::Identifier,
        )?;
        if fields
            .as_ref()
            .is_none_or(|fields| !fields.contains_key("last_change"))
        {
            self.default_attribute(
                builder,
                node_r,
                node_value,
                NodeKind::SpecHierarchy,
                AttributeKind::LastChange,
                Value::DateTime(EPOCH.into()),
            )?;
        }
        let (object_r, object_value) = self
            .hierarchy_origins
            .get(&(hierarchy_id.clone(), "object".into()))
            .map(|(resource, value)| (*resource, value))
            .unwrap_or((r, object_value));
        self.emit(
            builder,
            object_r,
            object_value,
            Event::Reference {
                role: AssociationKind::Object,
                identifier: object,
            },
        )?;

        if let Some(fields) = fields {
            for (&key, &field) in &fields {
                if matches!(key, "id" | "object" | "children") {
                    continue;
                }
                let (field_r, field) = self
                    .hierarchy_origins
                    .get(&(hierarchy_id.clone(), key.to_owned()))
                    .map(|(resource, value)| (*resource, value))
                    .unwrap_or((r, field));
                let field_source = &self.sources[field_r];
                if key == "alternative_id" {
                    let identifier = alternative_identifier(field_source, field)?;
                    self.emit(
                        builder,
                        field_r,
                        field,
                        Event::BeginNode {
                            class: NodeClass::Concrete(
                                ReqIfNonAbstractNodeKind::new(NodeKind::AlternativeId)
                                    .expect("concrete kind"),
                            ),
                            role: Some(AssociationKind::AlternativeId),
                        },
                    )?;
                    self.attribute(
                        builder,
                        field_r,
                        identifier,
                        NodeKind::AlternativeId,
                        AttributeKind::Identifier,
                    )?;
                    self.emit(builder, field_r, field, Event::EndNode)?;
                    continue;
                }
                if key == "editable_attributes" {
                    for definition in array(field_source, field)? {
                        self.emit(
                            builder,
                            field_r,
                            definition,
                            Event::Reference {
                                role: AssociationKind::EditableAttributes,
                                identifier: text(field_source, definition)?,
                            },
                        )?;
                    }
                    continue;
                }
                if key == "last_change" {
                    self.attribute(
                        builder,
                        field_r,
                        field,
                        NodeKind::SpecHierarchy,
                        AttributeKind::LastChange,
                    )?;
                    continue;
                }
                if let Some(attribute) = NodeKind::SpecHierarchy
                    .attributes()
                    .find(|attribute| spelling(attribute.kind) == key)
                {
                    self.attribute(
                        builder,
                        field_r,
                        field,
                        NodeKind::SpecHierarchy,
                        attribute.kind,
                    )?;
                    continue;
                }
                return Err(error(
                    field_source,
                    field,
                    format!("unknown authoring field {key:?} on SpecHierarchy"),
                ));
            }
            if add_locator && !fields.contains_key("alternative_id") {
                let alternative = string(
                    source_locator(&self.sources[node_r], node_value.span.clone())?,
                    node_value.span.clone(),
                );
                self.emit(
                    builder,
                    node_r,
                    node_value,
                    Event::BeginNode {
                        class: NodeClass::Concrete(
                            ReqIfNonAbstractNodeKind::new(NodeKind::AlternativeId)
                                .expect("concrete kind"),
                        ),
                        role: Some(AssociationKind::AlternativeId),
                    },
                )?;
                self.attribute(
                    builder,
                    node_r,
                    &alternative,
                    NodeKind::AlternativeId,
                    AttributeKind::Identifier,
                )?;
                self.emit(builder, node_r, node_value, Event::EndNode)?;
            }
            if let Some(children) = fields.get("children") {
                let (children_r, children) = self
                    .hierarchy_origins
                    .get(&(hierarchy_id, "children".into()))
                    .map(|(resource, _)| (*resource, *children))
                    .unwrap_or((node_r, *children));
                for (index, child) in array(&self.sources[children_r], children)?
                    .iter()
                    .enumerate()
                {
                    let mut child_path = path.to_vec();
                    child_path.push(index);
                    self.hierarchy(
                        builder,
                        children_r,
                        specification,
                        &child_path,
                        child,
                        add_locator,
                    )?;
                }
            }
        }
        self.emit(builder, node_r, node_value, Event::EndNode)
    }

    fn lower(
        &self,
        builder: &mut ResourceBuilder,
        r: usize,
        declaration: &Declaration,
        role: AssociationKind,
    ) -> Result<(), Diagnostic> {
        let source = &self.sources[r];
        let at = &declaration.value;
        let fields = table(source, at)?;
        let id_value = required(source, at, &fields, "id")?;
        let id = text(source, id_value)?;
        let mut class = family(source, declaration)?;
        if class == NodeClass::UnresolvedAttributeDefinition {
            class = NodeClass::Concrete(self.definition_kind(id)?);
        }
        let NodeClass::Concrete(concrete_kind) = class else {
            unreachable!("attribute definitions are resolved before lowering")
        };
        let kind = concrete_kind.kind();
        self.emit(
            builder,
            r,
            at,
            Event::BeginNode {
                class,
                role: Some(role),
            },
        )?;
        for (key, value) in &fields {
            let (field_r, value) = self
                .origins
                .get(&(id.to_owned(), (*key).to_owned()))
                .map(|(r, v)| (*r, v))
                .unwrap_or((r, *value));
            if *key == "id" {
                self.attribute(builder, r, value, kind, AttributeKind::Identifier)?;
                continue;
            }
            if *key == "alternative_id"
                && kind.association(AssociationKind::AlternativeId).is_some()
            {
                let source = &self.sources[field_r];
                let identifier = alternative_identifier(source, value)?;
                text(source, identifier)?;
                self.emit(
                    builder,
                    field_r,
                    value,
                    Event::BeginNode {
                        class: NodeClass::Concrete(
                            ReqIfNonAbstractNodeKind::new(NodeKind::AlternativeId)
                                .expect("concrete kind"),
                        ),
                        role: Some(AssociationKind::AlternativeId),
                    },
                )?;
                self.attribute(
                    builder,
                    field_r,
                    identifier,
                    NodeKind::AlternativeId,
                    AttributeKind::Identifier,
                )?;
                self.emit(builder, field_r, value, Event::EndNode)?;
                continue;
            }
            if (*key == "kind" && kind.is_a(NodeKind::DatatypeDefinition))
                || (*key == "key" && kind.is_a(NodeKind::AttributeDefinition))
            {
                continue;
            }
            if *key == "attributes" && kind.is_a(NodeKind::SpecType) {
                for entry in array(source, value)? {
                    let def_id = text(source, entry)?;
                    let (def_r, def) = &self.declarations[self.indices[def_id]];
                    self.lower(builder, *def_r, def, AssociationKind::SpecAttributes)?;
                }
                continue;
            }
            if *key == "specified_values" && kind == NodeKind::DatatypeDefinitionEnumeration {
                for entry in array(source, value)? {
                    self.enumeration_literal(builder, field_r, entry)?;
                }
                continue;
            }
            if *key == "values" && kind.is_a(NodeKind::SpecElementWithAttributes) {
                let type_value = required(source, at, &fields, "type")?;
                let type_id = text(source, type_value)?;
                let keys = self.keys.get(type_id).ok_or_else(|| {
                    error(
                        source,
                        type_value,
                        format!("type {type_id:?} has no compact attribute keys"),
                    )
                })?;
                for (key, value) in table(&self.sources[field_r], value)? {
                    let (value_r, value) = self
                        .origins
                        .get(&(id.to_owned(), format!("values.{key}")))
                        .map(|(r, v)| (*r, v))
                        .unwrap_or((field_r, value));
                    let definition = keys.get(key).ok_or_else(|| {
                        error(
                            &self.sources[value_r],
                            value,
                            format!("unknown attribute key {key:?} on type {type_id:?}"),
                        )
                    })?;
                    self.value(builder, value_r, value, definition)?;
                }
                continue;
            }
            if *key == "children" && kind == NodeKind::Specification {
                let generated_source = fields
                    .get("type")
                    .and_then(|value| text(source, value).ok())
                    == Some("REQIF-SOURCE-SPECIFICATION-TYPE");
                for (index, entry) in array(source, value)?.iter().enumerate() {
                    self.hierarchy(builder, r, id, &[index], entry, !generated_source)?;
                }
                continue;
            }
            if let Some(attr) = kind.attributes().find(|a| spelling(a.kind) == *key) {
                self.attribute(builder, field_r, value, kind, attr.kind)?;
            } else if let Some(association) = kind.associations().find(|a| {
                !a.association_type.is_composite()
                    && (spelling(a.role) == *key
                        || (*key == "datatype"
                            && kind.is_a(NodeKind::AttributeDefinition)
                            && a.role == AssociationKind::Type))
            }) {
                self.emit(
                    builder,
                    field_r,
                    value,
                    Event::Reference {
                        role: association.role,
                        identifier: text(&self.sources[field_r], value)?,
                    },
                )?;
            } else {
                return Err(error(
                    source,
                    value,
                    format!("unknown authoring field {key:?} on {kind:?}"),
                ));
            }
        }
        if kind.is_a(NodeKind::Identifiable) && !fields.contains_key("last_change") {
            self.default_attribute(
                builder,
                r,
                at,
                kind,
                AttributeKind::LastChange,
                Value::DateTime(EPOCH.into()),
            )?;
        }
        for spec in kind.attributes() {
            if fields.contains_key(spelling(spec.kind).as_str()) {
                continue;
            }
            let fallback = match (spec.kind, spec.datatype) {
                (AttributeKind::MaxLength, _) => Some(Value::Integer(i64::MAX)),
                (AttributeKind::Min, ValueKind::Integer) => Some(Value::Integer(i64::MIN)),
                (AttributeKind::Max, ValueKind::Integer) => Some(Value::Integer(i64::MAX)),
                (AttributeKind::Min, ValueKind::Float) => Some(Value::Float(-f64::MAX)),
                (AttributeKind::Max, ValueKind::Float) => Some(Value::Float(f64::MAX)),
                (AttributeKind::Accuracy, _) => Some(Value::Integer(16)),
                _ => None,
            };
            if let Some(value) = fallback {
                self.default_attribute(builder, r, at, kind, spec.kind, value)?;
            }
        }
        self.emit(builder, r, at, Event::EndNode)
    }
}

// Hash domain, prefix, and components with u64 big-endian UTF-8 byte lengths.
// Default UUID identity includes source path/item evidence, but not line positions.
// The domain preserves IDs generated by earlier versions.
fn stable_id(prefix: &str, parts: &[&str]) -> String {
    let mut name = Vec::new();
    for part in ["cargo-reqif2 generated identity", prefix]
        .into_iter()
        .chain(parts.iter().copied())
    {
        name.extend_from_slice(&(part.len() as u64).to_be_bytes());
        name.extend_from_slice(part.as_bytes());
    }
    format!(
        "{prefix}_{}",
        uuid::Uuid::new_v5(&uuid::Uuid::NAMESPACE_URL, &name)
    )
}

fn item_id(prefix: &str, item: &str) -> Option<String> {
    let name = item.rsplit("::").next().filter(|name| !name.is_empty())?;
    let mut suffix = String::new();
    for character in name.chars() {
        if character.is_alphanumeric() || character == '_' {
            suffix.extend(character.to_uppercase());
        } else if !suffix.ends_with('-') {
            suffix.push('-');
        }
    }
    let suffix = suffix.trim_matches('-');
    (!suffix.is_empty()).then(|| format!("{prefix}-{suffix}"))
}

/// Recognizes the lexical grammar for registered paths and named Markdown fences.
#[doc(hidden)]
pub fn is_rust_macro_path(path: &str) -> bool {
    path.split("::").all(|segment| {
        let name = segment.strip_prefix("r#").unwrap_or(segment);
        if name == "_" || (name != segment && matches!(name, "crate" | "self" | "super" | "Self")) {
            return false;
        }
        let mut chars = name.chars();
        chars
            .next()
            .is_some_and(|c| c == '_' || unicode_ident::is_xid_start(c))
            && chars.all(unicode_ident::is_xid_continue)
    })
}

/// Bare attribute names handled by the Rust collector rather than project profiles.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReservedRustAttribute {
    Doc,
    Specification,
    Hierarchy,
}

impl ReservedRustAttribute {
    /// Recognizes only unqualified attribute spellings, including bare raw identifiers.
    pub fn from_path(path: &str) -> Option<Self> {
        match path.strip_prefix("r#").unwrap_or(path) {
            "doc" => Some(Self::Doc),
            "reqif_specification" => Some(Self::Specification),
            "reqif_hierarchy" => Some(Self::Hierarchy),
            _ => None,
        }
    }
}

fn canonical_macro_path(path: &str) -> Option<Cow<'_, str>> {
    if !is_rust_macro_path(path) {
        return None;
    }
    // Validation ensures `r#` occurs only as a raw-identifier prefix.
    Some(if path.contains("r#") {
        Cow::Owned(path.replace("r#", ""))
    } else {
        Cow::Borrowed(path)
    })
}

fn candidate_macro_path(path: &str) -> Option<Cow<'_, str>> {
    canonical_macro_path(path.strip_prefix("::").unwrap_or(path))
}

fn registered_macro_path<'path>(
    source: &LoadedSource,
    value: &AuthoringValue,
    path: &'path str,
    profile_kind: &str,
) -> Result<Cow<'path, str>, Diagnostic> {
    if ReservedRustAttribute::from_path(path).is_some() {
        return Err(error(
            source,
            value,
            format!("reserved bare {profile_kind} macro path {path:?}"),
        ));
    }
    canonical_macro_path(path)
        .ok_or_else(|| error(source, value, format!("invalid {profile_kind} macro path")))
}

fn attach_hierarchy_declarations(resolver: &mut Resolver) -> Result<(), Diagnostic> {
    let mut hierarchy = Vec::<(usize, Declaration, String, String)>::new();
    let mut ordinary = Vec::new();
    for (resource, declaration) in std::mem::take(&mut resolver.declarations) {
        if declaration.family != "spec-hierarchy" {
            ordinary.push((resource, declaration));
            continue;
        }
        let source = &resolver.sources[resource];
        let fields = table(source, &declaration.value)?;
        let id = text(source, required(source, &declaration.value, &fields, "id")?)?.to_owned();
        let parent = text(
            source,
            required(source, &declaration.value, &fields, "parent")?,
        )?
        .to_owned();
        hierarchy.push((resource, declaration, id, parent));
    }
    if hierarchy.is_empty() {
        resolver.declarations = ordinary;
        return Ok(());
    }

    let mut specifications = BTreeMap::new();
    for (index, (resource, declaration)) in ordinary.iter().enumerate() {
        if declaration.family != "specification" {
            continue;
        }
        let fields = table(&resolver.sources[*resource], &declaration.value)?;
        let id_value = required(
            &resolver.sources[*resource],
            &declaration.value,
            &fields,
            "id",
        )?;
        let id = text(&resolver.sources[*resource], id_value)?;
        specifications.insert(id.to_owned(), index);
    }
    let mut hierarchy_ids = BTreeMap::new();
    for (index, (resource, declaration, id, _)) in hierarchy.iter().enumerate() {
        if let Some(first) = hierarchy_ids.insert(id.clone(), index) {
            let mut diagnostic = error(
                &resolver.sources[*resource],
                &declaration.value,
                format!("duplicate hierarchy identifier {id:?}"),
            );
            diagnostic.related.push(Location {
                path: resolver.sources[hierarchy[first].0].path().into(),
                span: Some(hierarchy[first].1.value.span.clone()),
            });
            return Err(diagnostic);
        }
        resolver.hierarchy_origins.insert(
            (id.clone(), String::new()),
            (*resource, declaration.value.clone()),
        );
        let fields = table(&resolver.sources[*resource], &declaration.value)?;
        for (key, value) in fields {
            if key != "parent" {
                resolver
                    .hierarchy_origins
                    .insert((id.clone(), key.into()), (*resource, value.clone()));
            }
        }
    }
    for (resource, declaration, _, parent) in &hierarchy {
        if !specifications.contains_key(parent) && !hierarchy_ids.contains_key(parent) {
            return Err(error(
                &resolver.sources[*resource],
                &declaration.value,
                format!(
                    "hierarchy parent {parent:?} must name a compact Specification or SpecHierarchy"
                ),
            ));
        }
    }
    for start in 0..hierarchy.len() {
        let mut path = Vec::new();
        let mut current = start;
        loop {
            if path.contains(&current) {
                let (resource, declaration, id, _) = &hierarchy[current];
                return Err(error(
                    &resolver.sources[*resource],
                    &declaration.value,
                    format!("hierarchy containment cycle at {id:?}"),
                ));
            }
            path.push(current);
            let parent = &hierarchy[current].3;
            if specifications.contains_key(parent) {
                break;
            }
            current = hierarchy_ids[parent];
        }
    }

    fn build(
        index: usize,
        resolver: &Resolver,
        hierarchy: &[(usize, Declaration, String, String)],
        children: &BTreeMap<String, Vec<usize>>,
        visiting: &mut Vec<usize>,
    ) -> Result<AuthoringValue, Diagnostic> {
        if visiting.contains(&index) {
            let (resource, declaration, id, _) = &hierarchy[index];
            return Err(error(
                &resolver.sources[*resource],
                &declaration.value,
                format!("hierarchy containment cycle at {id:?}"),
            ));
        }
        visiting.push(index);
        let (resource, declaration, id, _) = &hierarchy[index];
        let AuthoringValueKind::Table(source_fields) = &declaration.value.kind else {
            unreachable!()
        };
        let mut fields: Vec<_> = source_fields
            .iter()
            .filter(|(key, _)| key != "parent")
            .cloned()
            .collect();
        let mut nested =
            if let Some((_, value)) = fields.iter_mut().find(|(key, _)| key == "children") {
                array(&resolver.sources[*resource], value)?.to_vec()
            } else {
                Vec::new()
            };
        for child in children.get(id).into_iter().flatten() {
            nested.push(build(*child, resolver, hierarchy, children, visiting)?);
        }
        if !nested.is_empty() {
            if let Some((_, value)) = fields.iter_mut().find(|(key, _)| key == "children") {
                value.kind = AuthoringValueKind::Array(nested);
            } else {
                fields.push((
                    "children".into(),
                    AuthoringValue {
                        kind: AuthoringValueKind::Array(nested),
                        span: declaration.value.span.clone(),
                    },
                ));
            }
        }
        visiting.pop();
        Ok(AuthoringValue {
            kind: AuthoringValueKind::Table(fields),
            span: declaration.value.span.clone(),
        })
    }

    let mut children = BTreeMap::<String, Vec<usize>>::new();
    for (index, (_, _, _, parent)) in hierarchy.iter().enumerate() {
        children.entry(parent.clone()).or_default().push(index);
    }
    for (specification, index) in specifications {
        let Some(top) = children.get(&specification) else {
            continue;
        };
        let mut additions = Vec::new();
        for hierarchy_index in top {
            additions.push(build(
                *hierarchy_index,
                resolver,
                &hierarchy,
                &children,
                &mut Vec::new(),
            )?);
        }
        let resource = ordinary[index].0;
        let declaration = &mut ordinary[index].1;
        let AuthoringValueKind::Table(fields) = &mut declaration.value.kind else {
            unreachable!()
        };
        if let Some((_, value)) = fields.iter_mut().find(|(key, _)| key == "children") {
            let AuthoringValueKind::Array(existing) = &mut value.kind else {
                return Err(error(
                    &resolver.sources[resource],
                    value,
                    "specification children must be an array",
                ));
            };
            existing.extend(additions);
        } else {
            fields.push((
                "children".into(),
                AuthoringValue {
                    kind: AuthoringValueKind::Array(additions),
                    span: declaration.value.span.clone(),
                },
            ));
        }
    }
    resolver.declarations = ordinary;
    Ok(())
}

#[derive(Default)]
struct SourceTree {
    position: Option<usize>,
    objects: Vec<(usize, String)>,
    modules: BTreeMap<String, SourceTree>,
}

fn source_tree_has_objects(tree: &SourceTree) -> bool {
    !tree.objects.is_empty() || tree.modules.values().any(source_tree_has_objects)
}

fn generated_declaration(
    resolver: &mut Resolver,
    resource: usize,
    family_name: &str,
    fields: Vec<(&str, AuthoringValue)>,
) -> Result<(), Diagnostic> {
    let declaration = Declaration {
        family: family_name.into(),
        value: AuthoringValue {
            span: 0..0,
            kind: AuthoringValueKind::Table(
                fields
                    .into_iter()
                    .map(|(key, value)| (key.into(), value))
                    .collect(),
            ),
        },
        modules: Vec::new(),
    };
    let fields = table(&resolver.sources[resource], &declaration.value)?;
    let id_value = required(
        &resolver.sources[resource],
        &declaration.value,
        &fields,
        "id",
    )?;
    let id = text(&resolver.sources[resource], id_value)?;
    if let Some((_, first)) = resolver.ids.get(id) {
        let mut diagnostic = error(
            &resolver.sources[resource],
            id_value,
            format!("duplicate generated identifier {id:?}"),
        );
        diagnostic.related.push(first.clone());
        return Err(diagnostic);
    }
    let kind = family(&resolver.sources[resource], &declaration)?.schema_kind();
    resolver.ids.insert(
        id.into(),
        (
            kind,
            Location {
                path: resolver.sources[resource].path().into(),
                span: Some(0..0),
            },
        ),
    );
    resolver.declarations.push((resource, declaration));
    Ok(())
}

fn source_object(
    resolver: &mut Resolver,
    resource: usize,
    id: &str,
    kind: &str,
    long_name: &str,
) -> Result<(), Diagnostic> {
    generated_declaration(
        resolver,
        resource,
        "spec-object",
        vec![
            ("id", string(id, 0..0)),
            ("type", string(kind, 0..0)),
            ("long_name", string(long_name, 0..0)),
        ],
    )
}

fn source_module(
    resolver: &mut Resolver,
    resource: usize,
    package: &str,
    source_path: &str,
    parent_path: &[String],
    name: &str,
    tree: &SourceTree,
) -> Result<(usize, AuthoringValue), Diagnostic> {
    let mut path = parent_path.to_vec();
    path.push(name.into());
    let joined = path.join("::");
    let id = stable_id("C", &["source-module", package, source_path, &joined]);
    source_object(resolver, resource, &id, "REQIF-SOURCE-MODULE-TYPE", name)?;
    let children = source_children(resolver, resource, package, source_path, &path, tree)?;
    Ok((
        tree.position.unwrap_or_else(|| {
            tree.objects
                .iter()
                .map(|(position, _)| *position)
                .min()
                .unwrap_or(0)
        }),
        AuthoringValue {
            span: 0..0,
            kind: AuthoringValueKind::Table(vec![
                ("object".into(), string(id, 0..0)),
                (
                    "children".into(),
                    AuthoringValue {
                        span: 0..0,
                        kind: AuthoringValueKind::Array(children),
                    },
                ),
            ]),
        },
    ))
}

fn source_children(
    resolver: &mut Resolver,
    resource: usize,
    package: &str,
    source_path: &str,
    module_path: &[String],
    tree: &SourceTree,
) -> Result<Vec<AuthoringValue>, Diagnostic> {
    let mut children: Vec<(usize, AuthoringValue)> = tree
        .objects
        .iter()
        .map(|(position, id)| (*position, string(id, 0..0)))
        .collect();
    for (name, child) in &tree.modules {
        if !source_tree_has_objects(child) {
            continue;
        }
        children.push(source_module(
            resolver,
            resource,
            package,
            source_path,
            module_path,
            name,
            child,
        )?);
    }
    children.sort_by_key(|(position, _)| *position);
    Ok(children.into_iter().map(|(_, value)| value).collect())
}

fn generate_source_hierarchy(
    resolver: &mut Resolver,
    source_resources: &[Option<SourceResource>],
    source_modules: &[Vec<SourceModule>],
    existing_objects: &[Vec<(String, usize)>],
    hierarchy: (usize, SourceHierarchy),
) -> Result<(), Diagnostic> {
    let (owner, hierarchy) = hierarchy;
    let mut authored_objects: Vec<_> = resolver
        .declarations
        .iter()
        .filter_map(|(resource, declaration)| {
            if declaration.family != "spec-object" || source_resources[*resource].is_none() {
                return None;
            }
            let fields = table(&resolver.sources[*resource], &declaration.value).ok()?;
            let id = text(&resolver.sources[*resource], fields.get("id").copied()?).ok()?;
            Some((
                *resource,
                declaration.value.span.start,
                declaration.modules.clone(),
                id.to_owned(),
            ))
        })
        .collect();
    for (resource, objects) in existing_objects.iter().enumerate() {
        authored_objects.extend(
            objects
                .iter()
                .map(|(id, position)| (resource, *position, Vec::new(), id.clone())),
        );
    }

    for (id, family) in [
        ("REQIF-SOURCE-PACKAGE-TYPE", "spec-object-type"),
        ("REQIF-SOURCE-TOML-TYPE", "spec-object-type"),
        ("REQIF-SOURCE-RUST-TYPE", "spec-object-type"),
        ("REQIF-SOURCE-YAML-TYPE", "spec-object-type"),
        ("REQIF-SOURCE-MARKDOWN-TYPE", "spec-object-type"),
        ("REQIF-SOURCE-MODULE-TYPE", "spec-object-type"),
        ("REQIF-SOURCE-SPECIFICATION-TYPE", "specification-type"),
    ] {
        generated_declaration(resolver, owner, family, vec![("id", string(id, 0..0))])?;
    }

    let mut packages: Vec<(String, Vec<AuthoringValue>)> = Vec::new();
    let mut package_indices = HashMap::new();
    for (resource, source) in source_resources.iter().enumerate() {
        let Some(source) = source else { continue };
        let mut tree = SourceTree::default();
        for module in &source_modules[resource] {
            let mut current = &mut tree;
            for component in &module.path {
                current = current.modules.entry(component.clone()).or_default();
                current.position = Some(current.position.map_or(module.span.start, |position| {
                    position.min(module.span.start)
                }));
            }
        }
        for (_, position, modules, id) in authored_objects
            .iter()
            .filter(|(object_resource, _, _, _)| *object_resource == resource)
        {
            let mut current = &mut tree;
            for component in modules {
                current = current.modules.entry(component.clone()).or_default();
            }
            current.objects.push((*position, id.clone()));
        }
        if !source_tree_has_objects(&tree) {
            continue;
        }
        let resource_id = stable_id(
            "C",
            &[
                "source-resource",
                &source.package,
                match source.kind {
                    SourceResourceKind::Rust => "rust",
                    SourceResourceKind::Toml => "toml",
                    SourceResourceKind::Yaml => "yaml",
                    SourceResourceKind::Markdown => "markdown",
                },
                &source.path,
            ],
        );
        source_object(
            resolver,
            resource,
            &resource_id,
            match source.kind {
                SourceResourceKind::Rust => "REQIF-SOURCE-RUST-TYPE",
                SourceResourceKind::Toml => "REQIF-SOURCE-TOML-TYPE",
                SourceResourceKind::Yaml => "REQIF-SOURCE-YAML-TYPE",
                SourceResourceKind::Markdown => "REQIF-SOURCE-MARKDOWN-TYPE",
            },
            &source.path,
        )?;
        let children = source_children(
            resolver,
            resource,
            &source.package,
            &source.path,
            &[],
            &tree,
        )?;
        let resource_hierarchy = AuthoringValue {
            span: 0..0,
            kind: AuthoringValueKind::Table(vec![
                ("object".into(), string(resource_id, 0..0)),
                (
                    "children".into(),
                    AuthoringValue {
                        span: 0..0,
                        kind: AuthoringValueKind::Array(children),
                    },
                ),
            ]),
        };
        let package_index = *package_indices
            .entry(source.package.clone())
            .or_insert_with(|| {
                packages.push((source.package.clone(), Vec::new()));
                packages.len() - 1
            });
        packages[package_index].1.push(resource_hierarchy);
    }

    let mut package_hierarchies = Vec::new();
    for (package, resources) in packages {
        let package_id = stable_id("C", &["source-package", &package]);
        source_object(
            resolver,
            owner,
            &package_id,
            "REQIF-SOURCE-PACKAGE-TYPE",
            &package,
        )?;
        package_hierarchies.push(AuthoringValue {
            span: 0..0,
            kind: AuthoringValueKind::Table(vec![
                ("object".into(), string(package_id, 0..0)),
                (
                    "children".into(),
                    AuthoringValue {
                        span: 0..0,
                        kind: AuthoringValueKind::Array(resources),
                    },
                ),
            ]),
        });
    }
    let specification_id = stable_id("S", &["source-hierarchy", &hierarchy.name]);
    generated_declaration(
        resolver,
        owner,
        "specification",
        vec![
            ("id", string(specification_id, 0..0)),
            ("type", string("REQIF-SOURCE-SPECIFICATION-TYPE", 0..0)),
            ("long_name", string("Source structure", 0..0)),
            (
                "children",
                AuthoringValue {
                    span: 0..0,
                    kind: AuthoringValueKind::Array(package_hierarchies),
                },
            ),
        ],
    )?;
    Ok(())
}

/// Resolve compact syntax only after the complete resource batch is available.
/// Returned resources preserve caller order. Candidate-only resources with no
/// registered annotation are omitted because they contribute no ReqIF data.
pub fn resolve(mut resources: Vec<ResourceStore>) -> Result<Vec<ResourceStore>, Vec<Diagnostic>> {
    resolve_inner(&mut resources).map_err(|e| vec![e])?;
    resources.retain(|resource| !resource.is_discarded());
    Ok(resources)
}

fn resolve_inner(resources: &mut [ResourceStore]) -> Result<(), Diagnostic> {
    if resources
        .iter()
        .all(|r| r.authoring.declarations.is_empty() && r.authoring.source_hierarchy.is_none())
    {
        return Ok(());
    }
    let mut resolver = Resolver {
        sources: resources.iter().map(|r| r.source.clone()).collect(),
        declarations: Vec::new(),
        ids: BTreeMap::new(),
        indices: BTreeMap::new(),
        defaults: BTreeMap::new(),
        keys: BTreeMap::new(),
        origins: BTreeMap::new(),
        hierarchy_origins: BTreeMap::new(),
    };
    let mut profiles = BTreeMap::<String, (usize, AuthoringValue)>::new();
    let mut declaration_profiles = BTreeMap::<String, (usize, AuthoringValue)>::new();
    let mut annotations = Vec::new();
    let mut candidates = Vec::new();
    let mut declaration_candidates = Vec::new();
    let mut candidate_only = vec![false; resources.len()];
    let mut selected_candidates = vec![false; resources.len()];
    let mut first_compact = None;
    let mut source_resources = vec![None; resources.len()];
    let mut source_modules = (0..resources.len()).map(|_| Vec::new()).collect::<Vec<_>>();
    let mut source_existing_objects = (0..resources.len()).map(|_| Vec::new()).collect::<Vec<_>>();
    let mut source_hierarchy = None;
    for (r, resource) in resources.iter_mut().enumerate() {
        source_existing_objects[r] = resource
            .declarations()
            .filter(|(_, kind, _)| *kind == NodeKind::SpecObject)
            .map(|(id, _, location)| {
                (
                    id.to_owned(),
                    location.span.as_ref().map_or(0, |span| span.start),
                )
            })
            .collect();
        for (id, kind, location) in resource.declarations() {
            if let Some((_, first)) = resolver.ids.insert(id.into(), (kind, location.clone())) {
                let mut e = Diagnostic::at(
                    location.path.clone(),
                    location.span.clone(),
                    format!("duplicate identifier {id:?}"),
                );
                e.related.push(first);
                return Err(e);
            }
        }
        let authoring = std::mem::take(&mut resource.authoring);
        source_resources[r] = authoring.source;
        source_modules[r] = authoring.modules;
        if let Some(hierarchy) = authoring.source_hierarchy
            && source_hierarchy.replace((r, hierarchy)).is_some()
        {
            return Err(Diagnostic::at(
                resolver.sources[r].path(),
                Some(0..0),
                "source hierarchy generation was enabled more than once",
            ));
        }
        candidate_only[r] = !resource.has_model_data()
            && !authoring.declarations.is_empty()
            && authoring.declarations.iter().all(|declaration| {
                matches!(
                    declaration.family.as_str(),
                    "annotation-use" | "declaration-use"
                )
            });
        for declaration in authoring.declarations {
            if declaration.family == "annotation-use" {
                candidates.push((r, declaration));
                continue;
            }
            if declaration.family == "declaration-use" {
                declaration_candidates.push((r, declaration));
                continue;
            }
            first_compact.get_or_insert(r);
            let source = &resolver.sources[r];
            let fields = table(source, &declaration.value)?;
            if matches!(
                declaration.family.as_str(),
                "defaults" | "annotations" | "declarations"
            ) {
                for (key, value) in fields {
                    let map = if declaration.family == "defaults" {
                        if !matches!(
                            key,
                            "last_change" | "creation_time" | "identifier" | "title" | "max_length"
                        ) {
                            return Err(error(source, value, format!("unknown default {key:?}")));
                        }
                        let valid = match (&value.kind, key) {
                            (AuthoringValueKind::Scalar(Value::Integer(n)), "max_length") => {
                                *n >= 0
                            }
                            (AuthoringValueKind::Scalar(Value::String(_)), k) => k != "max_length",
                            (
                                AuthoringValueKind::Scalar(Value::DateTime(_)),
                                "last_change" | "creation_time",
                            ) => true,
                            _ => false,
                        };
                        if !valid {
                            return Err(error(source, value, format!("invalid default {key:?}")));
                        }
                        if key == "identifier" && !crate::store::is_ncname(text(source, value)?) {
                            return Err(error(
                                source,
                                value,
                                "default identifier must be a valid XML NCName",
                            ));
                        }
                        if matches!(key, "last_change" | "creation_time") {
                            let AuthoringValueKind::Scalar(date) = &value.kind else {
                                unreachable!()
                            };
                            if time::OffsetDateTime::parse(
                                date.as_str().unwrap(),
                                &time::format_description::well_known::Rfc3339,
                            )
                            .is_err()
                            {
                                return Err(error(
                                    source,
                                    value,
                                    format!(
                                        "default {key} must be a valid explicit RFC3339 timestamp"
                                    ),
                                ));
                            }
                        }
                        &mut resolver.defaults
                    } else if declaration.family == "annotations" {
                        &mut profiles
                    } else {
                        &mut declaration_profiles
                    };
                    if let Some((first_r, first)) = map.get(key) {
                        if !same_value(first, value) {
                            let mut e = error(
                                source,
                                value,
                                format!("conflicting {} {key:?}", declaration.family),
                            );
                            e.related.push(Location {
                                path: resolver.sources[*first_r].path().into(),
                                span: Some(first.span.clone()),
                            });
                            return Err(e);
                        }
                    } else {
                        map.insert(key.into(), (r, value.clone()));
                    }
                }
            } else {
                resolver.declarations.push((r, declaration));
            }
        }
    }
    attach_hierarchy_declarations(&mut resolver)?;
    // Compact specifications may omit their otherwise mandatory Type. Supply an
    // empty model SpecificationType, never infer a project type from order.
    let mut implicit_specification_type = None;
    for (r, declaration) in &mut resolver.declarations {
        if declaration.family != "specification" {
            continue;
        }
        let fields = table(&resolver.sources[*r], &declaration.value)?;
        if fields.contains_key("type") {
            continue;
        }
        let at = declaration.value.span.clone();
        implicit_specification_type.get_or_insert((*r, at.clone()));
        let AuthoringValueKind::Table(fields) = &mut declaration.value.kind else {
            unreachable!()
        };
        fields.push(("type".into(), string("REQIF-SPECIFICATION-TYPE", at)));
    }
    if let Some((r, span)) = implicit_specification_type {
        resolver.declarations.push((
            r,
            Declaration {
                family: "specification-type".into(),
                value: AuthoringValue {
                    kind: AuthoringValueKind::Table(vec![(
                        "id".into(),
                        string("REQIF-SPECIFICATION-TYPE", span.clone()),
                    )]),
                    span,
                },
                modules: Vec::new(),
            },
        ));
    }
    for (index, (r, declaration)) in resolver.declarations.iter().enumerate() {
        let source = &resolver.sources[*r];
        let fields = table(source, &declaration.value)?;
        let value = required(source, &declaration.value, &fields, "id")?;
        let id = text(source, value)?;
        let kind = family(source, declaration)?.schema_kind();
        if let Some((_, first)) = resolver.ids.get(id) {
            let mut e = error(source, value, format!("duplicate identifier {id:?}"));
            e.related.push(first.clone());
            return Err(e);
        }
        resolver.ids.insert(
            id.into(),
            (
                kind,
                Location {
                    path: source.path().into(),
                    span: Some(value.span.clone()),
                },
            ),
        );
        resolver.indices.insert(id.into(), index);
        if kind == NodeKind::DatatypeDefinitionEnumeration
            && let Some(specified_values) = fields.get("specified_values")
        {
            for literal in array(source, specified_values)? {
                let literal_fields = table(source, literal)?;
                let literal_id_value = required(source, literal, &literal_fields, "id")?;
                let literal_id = text(source, literal_id_value)?;
                if let Some((_, first)) = resolver.ids.get(literal_id) {
                    let mut e = error(
                        source,
                        literal_id_value,
                        format!("duplicate identifier {literal_id:?}"),
                    );
                    e.related.push(first.clone());
                    return Err(e);
                }
                resolver.ids.insert(
                    literal_id.into(),
                    (
                        NodeKind::EnumValue,
                        Location {
                            path: source.path().into(),
                            span: Some(literal_id_value.span.clone()),
                        },
                    ),
                );
            }
        }
    }
    let mut owners = BTreeMap::new();
    for (r, declaration) in &resolver.declarations {
        let source = &resolver.sources[*r];
        if !family(source, declaration)?
            .schema_kind()
            .is_a(NodeKind::SpecType)
        {
            continue;
        }
        let fields = table(source, &declaration.value)?;
        let id = text(source, fields["id"])?;
        let mut keys = BTreeMap::new();
        if let Some(attributes) = fields.get("attributes") {
            for entry in array(source, attributes)? {
                let def_id = text(source, entry)?;
                let index = resolver.indices.get(def_id).ok_or_else(|| {
                    error(
                        source,
                        entry,
                        format!("missing compact attribute definition {def_id:?}"),
                    )
                })?;
                let (dr, definition) = &resolver.declarations[*index];
                if definition.family != "attribute-definition" {
                    return Err(error(
                        source,
                        entry,
                        format!("{def_id:?} is not an attribute definition"),
                    ));
                }
                if owners.insert(def_id.to_owned(), id.to_owned()).is_some() {
                    return Err(error(
                        source,
                        entry,
                        format!("attribute definition {def_id:?} must have exactly one owner"),
                    ));
                }
                let df = table(&resolver.sources[*dr], &definition.value)?;
                let key_value = required(&resolver.sources[*dr], &definition.value, &df, "key")?;
                let key = text(&resolver.sources[*dr], key_value)?;
                if keys.insert(key.to_owned(), def_id.to_owned()).is_some() {
                    return Err(error(
                        &resolver.sources[*dr],
                        key_value,
                        format!("duplicate attribute key {key:?} on type {id:?}"),
                    ));
                }
            }
        }
        resolver.keys.insert(id.to_owned(), keys);
    }
    for (r, declaration) in &resolver.declarations {
        if declaration.family == "attribute-definition" {
            let source = &resolver.sources[*r];
            let fields = table(source, &declaration.value)?;
            let id = text(source, fields["id"])?;
            if !owners.contains_key(id) {
                return Err(error(
                    source,
                    &declaration.value,
                    format!("attribute definition {id:?} has no owner"),
                ));
            }
        }
    }
    // Validate even unused profiles; configuration is never silently ignored.
    let mut macros = BTreeMap::new();
    let mut declaration_macros = BTreeMap::new();
    for (profile, (r, config)) in &declaration_profiles {
        let source = &resolver.sources[*r];
        let fields = table(source, config)?;
        for (key, value) in &fields {
            if !matches!(*key, "type" | "macros" | "links") {
                return Err(error(
                    source,
                    value,
                    format!("unknown declaration configuration field {key:?}"),
                ));
            }
        }
        let type_value = required(source, config, &fields, "type")?;
        let type_id = text(source, type_value)?;
        if !resolver
            .ids
            .get(type_id)
            .is_some_and(|(kind, _)| *kind == NodeKind::SpecObjectType)
        {
            return Err(error(
                source,
                type_value,
                format!("declaration type {type_id:?} must name a SpecObjectType"),
            ));
        }
        let paths = required(source, config, &fields, "macros")?;
        for value in array(source, paths)? {
            let path = text(source, value)?;
            let key = registered_macro_path(source, value, path, "declaration")?;
            if declaration_macros
                .insert(key.into_owned(), profile.clone())
                .is_some()
            {
                return Err(error(
                    source,
                    value,
                    format!("duplicate declaration macro registration {path:?}"),
                ));
            }
        }
        if let Some(links) = fields.get("links") {
            for (link, relation_type) in table(source, links)? {
                let relation_type_id = text(source, relation_type)?;
                if !resolver
                    .ids
                    .get(relation_type_id)
                    .is_some_and(|(kind, _)| *kind == NodeKind::SpecRelationType)
                {
                    return Err(error(
                        source,
                        relation_type,
                        format!("declaration link {link:?} must name a SpecRelationType"),
                    ));
                }
            }
        }
    }
    for (profile, (r, config)) in &profiles {
        let source = &resolver.sources[*r];
        let fields = table(source, config)?;
        for (key, value) in &fields {
            if !matches!(
                *key,
                "type"
                    | "target"
                    | "evidence"
                    | "values"
                    | "macros"
                    | "relation_type"
                    | "relation_values"
                    | "id_prefix"
            ) {
                return Err(error(
                    source,
                    value,
                    format!("unknown annotation configuration field {key:?}"),
                ));
            }
        }
        if let Some(paths) = fields.get("macros") {
            for value in array(source, paths)? {
                let path = text(source, value)?;
                let key = registered_macro_path(source, value, path, "annotation")?;
                if declaration_macros.contains_key(key.as_ref())
                    || macros.insert(key.into_owned(), profile.clone()).is_some()
                {
                    return Err(error(
                        source,
                        value,
                        format!("duplicate annotation macro registration {path:?}"),
                    ));
                }
            }
        }
        if fields.contains_key("relation_values") && !fields.contains_key("relation_type") {
            return Err(error(
                source,
                fields["relation_values"],
                "relation_values requires relation_type",
            ));
        }
        if let Some(value) = fields.get("relation_type") {
            let id = text(source, value)?;
            if !resolver
                .ids
                .get(id)
                .is_some_and(|(kind, _)| *kind == NodeKind::SpecRelationType)
            {
                return Err(error(
                    source,
                    value,
                    "annotation relation_type must name a SpecRelationType",
                ));
            }
        }
        if let Some(value) = fields.get("id_prefix") {
            let prefix = text(source, value)?;
            if prefix.is_empty() {
                return Err(error(
                    source,
                    value,
                    "annotation id_prefix must not be empty",
                ));
            }
        }
        for key in if fields.contains_key("relation_type") {
            &["type"][..]
        } else {
            &["type", "target", "evidence"][..]
        } {
            text(source, required(source, config, &fields, key)?)?;
        }
        let type_id = text(source, fields["type"])?;
        if !resolver
            .ids
            .get(type_id)
            .is_some_and(|(kind, _)| *kind == NodeKind::SpecObjectType)
        {
            return Err(error(
                source,
                fields["type"],
                format!("annotation type {type_id:?} must name a SpecObjectType"),
            ));
        }
        let keys = resolver.keys.get(type_id).ok_or_else(|| {
            error(
                source,
                fields["type"],
                "annotation type requires compact attribute keys",
            )
        })?;
        let mut assigned = BTreeMap::new();
        for field in ["target", "evidence"] {
            let Some(value) = fields.get(field).copied() else {
                continue;
            };
            let key = text(source, value)?;
            let definition = keys.get(key).ok_or_else(|| {
                error(
                    source,
                    value,
                    format!("unknown annotation attribute key {key:?}"),
                )
            })?;
            if resolver.definition_kind(definition)?
                != ReqIfNonAbstractNodeKind::new(NodeKind::AttributeDefinitionString)
                    .expect("concrete kind")
            {
                return Err(error(
                    source,
                    value,
                    format!("annotation {field} must use a string attribute"),
                ));
            }
            if assigned.insert(key, value).is_some() {
                return Err(error(
                    source,
                    value,
                    format!("duplicate annotation attribute key {key:?}"),
                ));
            }
        }
        if let Some(values) = fields.get("values") {
            for (key, value) in table(source, values)? {
                if !keys.contains_key(key) {
                    return Err(error(
                        source,
                        value,
                        format!("unknown annotation attribute key {key:?}"),
                    ));
                }
                if assigned.insert(key, value).is_some() {
                    return Err(error(
                        source,
                        value,
                        format!("duplicate annotation attribute key {key:?}"),
                    ));
                }
            }
        }
    }
    for (r, candidate) in declaration_candidates {
        let source = &resolver.sources[r];
        let fields = table(source, &candidate.value)?;
        let path = text(source, required(source, &candidate.value, &fields, "path")?)?;
        let Some(profile) =
            candidate_macro_path(path).and_then(|key| declaration_macros.get(key.as_ref()))
        else {
            continue;
        };
        selected_candidates[r] = true;
        for (key, value) in &fields {
            if !matches!(*key, "path" | "item" | "fields" | "locator" | "error") {
                return Err(error(
                    source,
                    value,
                    format!("unknown declaration-use field {key:?}"),
                ));
            }
        }
        if let Some(value) = fields.get("error") {
            return Err(Diagnostic::at(
                source.path(),
                Some(span_or_site(value, &candidate.value)),
                text(source, value)?,
            ));
        }
        let item = text(source, required(source, &candidate.value, &fields, "item")?)?;
        let locator = fields
            .get("locator")
            .map(|value| text(source, value))
            .transpose()?
            .map(str::to_owned)
            .unwrap_or_else(|| rust_item_locator(item));
        let declared = required(source, &candidate.value, &fields, "fields")?;
        let declared_fields = table(source, declared)?;
        let id_value = required(source, declared, &declared_fields, "id")?;
        let id = text(source, id_value)?;
        if let Some((_, first)) = resolver.ids.get(id) {
            let mut diagnostic = error(source, id_value, format!("duplicate identifier {id:?}"));
            diagnostic.related.push(first.clone());
            return Err(diagnostic);
        }
        let (profile_resource, config) = &declaration_profiles[profile];
        let profile_source = &resolver.sources[*profile_resource];
        let profile_fields = table(profile_source, config)?;
        let type_value = required(profile_source, config, &profile_fields, "type")?;
        let type_id = text(profile_source, type_value)?;
        let links = profile_fields
            .get("links")
            .map(|links| table(profile_source, links))
            .transpose()?
            .unwrap_or_default();
        let mut values = Vec::new();
        let mut object_fields = vec![
            ("id".into(), id_value.clone()),
            ("type".into(), string(type_id, candidate.value.span.clone())),
            (
                "alternative_id".into(),
                string(&locator, candidate.value.span.clone()),
            ),
        ];
        for (&key, &value) in &declared_fields {
            if key == "id" {
                continue;
            }
            if matches!(key, "long_name" | "description" | "last_change") {
                object_fields.push((key.to_owned(), value.clone()));
            } else if links.contains_key(key) {
            } else {
                values.push((key.to_owned(), value.clone()));
            }
        }
        object_fields.push((
            "values".into(),
            AuthoringValue {
                kind: AuthoringValueKind::Table(values),
                span: declared.span.clone(),
            },
        ));
        resolver.origins.insert(
            (id.to_owned(), "type".into()),
            (*profile_resource, type_value.clone()),
        );
        resolver.ids.insert(
            id.to_owned(),
            (
                NodeKind::SpecObject,
                Location {
                    path: source.path().into(),
                    span: Some(id_value.span.clone()),
                },
            ),
        );
        resolver.declarations.push((
            r,
            Declaration {
                family: "spec-object".into(),
                value: AuthoringValue {
                    kind: AuthoringValueKind::Table(object_fields),
                    span: candidate.value.span.clone(),
                },
                modules: candidate.modules.clone(),
            },
        ));
        for (link, relation_type) in links {
            let Some(targets) = declared_fields.get(link).copied() else {
                continue;
            };
            let targets: Vec<&AuthoringValue> = match &targets.kind {
                AuthoringValueKind::Scalar(Value::String(_)) => vec![targets],
                AuthoringValueKind::Array(targets) => targets.iter().collect(),
                _ => {
                    return Err(error(
                        source,
                        targets,
                        format!("declaration link {link:?} requires string target IDs"),
                    ));
                }
            };
            for target in targets {
                let target_id = text(source, target)?;
                let relation_id = stable_id("R", &[profile, id, link, target_id]);
                if resolver.ids.contains_key(&relation_id) {
                    return Err(error(
                        source,
                        target,
                        format!("duplicate generated identifier {relation_id:?}"),
                    ));
                }
                let relation_type_id = text(profile_source, relation_type)?;
                resolver.origins.insert(
                    (relation_id.clone(), "type".into()),
                    (*profile_resource, relation_type.clone()),
                );
                resolver.ids.insert(
                    relation_id.clone(),
                    (
                        NodeKind::SpecRelation,
                        Location {
                            path: source.path().into(),
                            span: Some(target.span.clone()),
                        },
                    ),
                );
                resolver.declarations.push((
                    r,
                    Declaration {
                        family: "spec-relation".into(),
                        value: AuthoringValue {
                            kind: AuthoringValueKind::Table(vec![
                                (
                                    "id".into(),
                                    string(&relation_id, candidate.value.span.clone()),
                                ),
                                (
                                    "type".into(),
                                    string(relation_type_id, candidate.value.span.clone()),
                                ),
                                ("source".into(), string(id, candidate.value.span.clone())),
                                ("target".into(), target.clone()),
                                (
                                    "alternative_id".into(),
                                    string(&locator, candidate.value.span.clone()),
                                ),
                            ]),
                            span: candidate.value.span.clone(),
                        },
                        modules: candidate.modules.clone(),
                    },
                ));
            }
        }
        first_compact.get_or_insert(r);
    }
    for (r, candidate) in candidates {
        let source = &resolver.sources[r];
        let fields = table(source, &candidate.value)?;
        let path = text(source, required(source, &candidate.value, &fields, "path")?)?;
        let Some(profile) = candidate_macro_path(path)
            .and_then(|key| macros.get(key.as_ref()))
            .cloned()
        else {
            continue;
        };
        selected_candidates[r] = true;
        for (key, value) in &fields {
            if !matches!(*key, "path" | "item" | "target" | "locator" | "error") {
                return Err(error(
                    source,
                    value,
                    format!("unknown annotation-use field {key:?}"),
                ));
            }
        }
        if let Some(value) = fields.get("error") {
            return Err(Diagnostic::at(
                source.path(),
                Some(span_or_site(value, &candidate.value)),
                text(source, value)?,
            ));
        }
        let item = text(source, required(source, &candidate.value, &fields, "item")?)?;
        let locator = fields
            .get("locator")
            .map(|value| text(source, value))
            .transpose()?
            .map(str::to_owned)
            .unwrap_or_else(|| rust_item_locator(item));
        let target_value = required(source, &candidate.value, &fields, "target")?;
        let target_values = match &target_value.kind {
            AuthoringValueKind::Scalar(Value::String(_)) => std::slice::from_ref(target_value),
            AuthoringValueKind::Array(values) => values,
            _ => {
                return Err(error(
                    source,
                    target_value,
                    "annotation target must be a string or array of strings",
                ));
            }
        };
        if target_values.is_empty() {
            return Err(error(
                source,
                target_value,
                "annotation target list cannot be empty",
            ));
        }
        let targets = target_values
            .iter()
            .map(|value| {
                Ok(AnnotationTarget {
                    id: text(source, value)?.into(),
                    span: span_or_site(value, &candidate.value),
                })
            })
            .collect::<Result<Vec<_>, Diagnostic>>()?;
        annotations.push((
            r,
            Annotation {
                profile,
                targets,
                item: item.into(),
                locator,
                modules: candidate.modules,
                span: candidate.value.span,
            },
        ));
        first_compact.get_or_insert(r);
    }
    for (index, resource) in resources.iter_mut().enumerate() {
        if candidate_only[index] && !selected_candidates[index] {
            resource.discard();
        }
    }
    if first_compact.is_none() && source_hierarchy.is_none() {
        return Ok(());
    }
    // Generated coverage objects must not become targets of later annotations.
    // Target eligibility is fixed by the declarations, not annotation order.
    let declared_objects: std::collections::BTreeSet<_> = resolver
        .ids
        .iter()
        .filter(|(_, (kind, _))| *kind == NodeKind::SpecObject)
        .map(|(id, _)| id.clone())
        .collect();
    for (r, annotation) in annotations {
        let source = &resolver.sources[r];
        let at = string("", annotation.span.clone());
        let (pr, config) = profiles.get(&annotation.profile).ok_or_else(|| {
            error(
                source,
                &at,
                format!("missing annotation profile {:?}", annotation.profile),
            )
        })?;
        let ps = &resolver.sources[*pr];
        let fields = table(ps, config)?;
        let mut targets = BTreeMap::new();
        for target in &annotation.targets {
            if targets.insert(target.id.as_str(), &target.span).is_some() {
                return Err(Diagnostic::at(
                    source.path(),
                    Some(target.span.clone()),
                    "duplicate annotation target",
                ));
            }
        }
        if targets.len() > 1 && !fields.contains_key("relation_type") {
            return Err(error(
                source,
                &at,
                "legacy annotation profiles accept only one target",
            ));
        }
        let evidence = format!("{}::{}", source.path().display(), annotation.item);
        // Preserve the established one-target identity while allowing one evidence
        // object to relate to several targets.
        let id = if let Some(prefix) = fields.get("id_prefix") {
            item_id(text(ps, prefix)?, &annotation.item).ok_or_else(|| {
                error(
                    source,
                    &at,
                    "cannot derive annotation identifier from item name",
                )
            })?
        } else {
            stable_id(
                "C",
                &[
                    &annotation.profile,
                    &evidence,
                    targets.first_key_value().unwrap().0,
                ],
            )
        };
        if resolver.ids.contains_key(&id) {
            return Err(error(
                source,
                &at,
                format!("duplicate generated identifier {id:?}"),
            ));
        }
        let locator = annotation.locator;
        for (target_index, (target, target_span)) in targets.into_iter().enumerate() {
            if !declared_objects.contains(target) {
                return Err(Diagnostic::at(
                    source.path(),
                    Some(target_span.clone()),
                    format!("annotation target {target:?} must name a declared SpecObject"),
                ));
            }
            if target_index == 0 {
                let mut values = Vec::new();
                if let Some(configured) = fields.get("values") {
                    for (key, value) in table(ps, configured)? {
                        resolver
                            .origins
                            .insert((id.clone(), format!("values.{key}")), (*pr, value.clone()));
                        let mut value = value.clone();
                        value.span = annotation.span.clone();
                        values.push((key.to_owned(), value));
                    }
                }
                for (field, content, span) in [
                    ("target", target, target_span),
                    ("evidence", evidence.as_str(), &annotation.span),
                ] {
                    if let Some(key) = fields.get(field) {
                        values.push((text(ps, key)?.into(), string(content, span.clone())));
                    }
                }
                resolver
                    .origins
                    .insert((id.clone(), "type".into()), (*pr, fields["type"].clone()));
                let value = AuthoringValue {
                    span: annotation.span.clone(),
                    kind: AuthoringValueKind::Table(vec![
                        ("id".into(), string(&id, annotation.span.clone())),
                        (
                            "alternative_id".into(),
                            string(&locator, annotation.span.clone()),
                        ),
                        (
                            "type".into(),
                            string(text(ps, fields["type"])?, annotation.span.clone()),
                        ),
                        (
                            "values".into(),
                            AuthoringValue {
                                kind: AuthoringValueKind::Table(values),
                                span: annotation.span.clone(),
                            },
                        ),
                    ]),
                };
                resolver.ids.insert(
                    id.clone(),
                    (
                        NodeKind::SpecObject,
                        Location {
                            path: source.path().into(),
                            span: Some(annotation.span.clone()),
                        },
                    ),
                );
                resolver.declarations.push((
                    r,
                    Declaration {
                        family: "spec-object".into(),
                        value,
                        modules: annotation.modules.clone(),
                    },
                ));
            }
            if let Some(relation_type) = fields.get("relation_type") {
                let relation_id = stable_id("R", &[&annotation.profile, &evidence, target]);
                if resolver.ids.contains_key(&relation_id) {
                    return Err(Diagnostic::at(
                        source.path(),
                        Some(target_span.clone()),
                        format!("duplicate generated identifier {relation_id:?}"),
                    ));
                }
                let mut entries = vec![
                    ("id".into(), string(&relation_id, annotation.span.clone())),
                    (
                        "type".into(),
                        string(text(ps, relation_type)?, annotation.span.clone()),
                    ),
                    ("source".into(), string(&id, annotation.span.clone())),
                    ("target".into(), string(target, target_span.clone())),
                    (
                        "alternative_id".into(),
                        string(&locator, annotation.span.clone()),
                    ),
                ];
                resolver.origins.insert(
                    (relation_id.clone(), "type".into()),
                    (*pr, (*relation_type).clone()),
                );
                if let Some(values) = fields.get("relation_values") {
                    resolver.origins.insert(
                        (relation_id.clone(), "values".into()),
                        (*pr, (*values).clone()),
                    );
                    for (key, value) in table(ps, values)? {
                        resolver.origins.insert(
                            (relation_id.clone(), format!("values.{key}")),
                            (*pr, value.clone()),
                        );
                    }
                    entries.push(("values".into(), (*values).clone()));
                }
                resolver.ids.insert(
                    relation_id,
                    (
                        NodeKind::SpecRelation,
                        Location {
                            path: source.path().into(),
                            span: Some(annotation.span.clone()),
                        },
                    ),
                );
                resolver.declarations.push((
                    r,
                    Declaration {
                        family: "spec-relation".into(),
                        value: AuthoringValue {
                            kind: AuthoringValueKind::Table(entries),
                            span: annotation.span.clone(),
                        },
                        modules: annotation.modules.clone(),
                    },
                ));
            }
        }
    }
    if let Some((requester, hierarchy)) = source_hierarchy {
        let first_retained = resources
            .iter()
            .position(|resource| !resource.is_discarded())
            .ok_or_else(|| {
                Diagnostic::at(
                    resolver.sources[requester].path(),
                    Some(0..0),
                    "source hierarchy requires at least one loaded resource",
                )
            })?;
        // The request applies to the whole document, even if its fragment had
        // only unregistered candidates and will not be joined.
        let owner = if resources[requester].is_discarded() {
            first_retained
        } else {
            requester
        };
        generate_source_hierarchy(
            &mut resolver,
            &source_resources,
            &source_modules,
            &source_existing_objects,
            (owner, hierarchy),
        )?;
        first_compact.get_or_insert(first_retained);
    }
    let auto_header = first_compact.filter(|_| !resources.iter().any(ResourceStore::has_header));
    for (r, resource) in resources.iter_mut().enumerate() {
        if resource.is_discarded() {
            continue;
        }
        let mut builder = ResourceBuilder::new(resource.source.clone());
        let at = string("", 0..0);
        resolver.emit(
            &mut builder,
            r,
            &at,
            Event::BeginNode {
                class: NodeClass::Concrete(
                    ReqIfNonAbstractNodeKind::new(NodeKind::Root).expect("concrete kind"),
                ),
                role: None,
            },
        )?;
        if auto_header == Some(r) {
            resolver.emit(
                &mut builder,
                r,
                &at,
                Event::BeginNode {
                    class: NodeClass::Concrete(
                        ReqIfNonAbstractNodeKind::new(NodeKind::Header).expect("concrete kind"),
                    ),
                    role: Some(AssociationKind::Header),
                },
            )?;
            for (attr, value) in [
                (AttributeKind::Identifier, Value::String("DOC-REQIF".into())),
                (AttributeKind::Title, Value::String("Requirements".into())),
                (AttributeKind::CreationTime, Value::DateTime(EPOCH.into())),
                (
                    AttributeKind::ReqIfVersion,
                    Value::String(crate::model::REQIF_SPEC_VERSION.into()),
                ),
                (
                    AttributeKind::ReqIfToolId,
                    Value::String("cargo-req".into()),
                ),
                (
                    AttributeKind::SourceToolId,
                    Value::String("cargo-req".into()),
                ),
            ] {
                resolver.default_attribute(&mut builder, r, &at, NodeKind::Header, attr, value)?;
            }
            resolver.emit(&mut builder, r, &at, Event::EndNode)?;
        }
        resolver.emit(
            &mut builder,
            r,
            &at,
            Event::BeginNode {
                class: NodeClass::Concrete(
                    ReqIfNonAbstractNodeKind::new(NodeKind::Content).expect("concrete kind"),
                ),
                role: Some(AssociationKind::Content),
            },
        )?;
        for (dr, declaration) in &resolver.declarations {
            if *dr != r || declaration.family == "attribute-definition" {
                continue;
            }
            let kind = family(&resolver.sources[r], declaration)?.schema_kind();
            let role = NodeKind::Content
                .associations()
                .find(|a| a.association_type.is_composite() && kind.is_a(a.target))
                .unwrap()
                .role;
            resolver.lower(&mut builder, r, declaration, role)?;
        }
        resolver.emit(&mut builder, r, &at, Event::EndNode)?;
        resolver.emit(&mut builder, r, &at, Event::EndNode)?;
        resource.append_lowered(
            builder
                .finish()
                .map_err(|e| e.into_iter().next().unwrap())?,
        );
    }
    // Lower configured literals through the same model-driven value path as used
    // annotations, then check their declared constraints without adding objects.
    // Synthetic validation IDs must not inherit origins from generated objects.
    resolver.origins.clear();
    for (r, config) in profiles.values() {
        let fields = table(&resolver.sources[*r], config)?;
        for (value_key, type_key, family, role) in [
            (
                "values",
                "type",
                "spec-object",
                AssociationKind::SpecObjects,
            ),
            (
                "relation_values",
                "relation_type",
                "spec-relation",
                AssociationKind::SpecRelations,
            ),
        ] {
            let Some(values) = fields.get(value_key) else {
                continue;
            };
            let mut builder = ResourceBuilder::new(resolver.sources[*r].clone());
            for (kind, role) in [
                (NodeKind::Root, None),
                (NodeKind::Content, Some(AssociationKind::Content)),
            ] {
                resolver.emit(
                    &mut builder,
                    *r,
                    config,
                    Event::BeginNode {
                        class: NodeClass::Concrete(
                            ReqIfNonAbstractNodeKind::new(kind).expect("concrete kind"),
                        ),
                        role,
                    },
                )?;
            }
            let mut entries = vec![
                ("id".into(), string("PROFILE", config.span.clone())),
                ("type".into(), fields[type_key].clone()),
                ("values".into(), (*values).clone()),
            ];
            if family == "spec-relation" {
                entries.push((
                    "source".into(),
                    string("PROFILE-SOURCE", config.span.clone()),
                ));
                entries.push((
                    "target".into(),
                    string("PROFILE-TARGET", config.span.clone()),
                ));
            }
            resolver.lower(
                &mut builder,
                *r,
                &Declaration {
                    family: family.into(),
                    value: AuthoringValue {
                        span: config.span.clone(),
                        kind: AuthoringValueKind::Table(entries),
                    },
                    modules: Vec::new(),
                },
                role,
            )?;
            for _ in 0..2 {
                resolver.emit(&mut builder, *r, config, Event::EndNode)?;
            }
            builder
                .finish()
                .map_err(|e| e.into_iter().next().unwrap())?
                .validate_profile_values(resources)?;
        }
    }
    Ok(())
}

fn same_value(a: &AuthoringValue, b: &AuthoringValue) -> bool {
    match (&a.kind, &b.kind) {
        (AuthoringValueKind::Scalar(a), AuthoringValueKind::Scalar(b)) => a == b,
        (AuthoringValueKind::Array(a), AuthoringValueKind::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same_value(a, b))
        }
        (AuthoringValueKind::Table(a), AuthoringValueKind::Table(b)) => {
            a.len() == b.len()
                && a.iter().all(|(k, v)| {
                    b.iter()
                        .find(|(key, _)| key == k)
                        .is_some_and(|(_, other)| same_value(v, other))
                })
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;

    fn s(value: &str) -> AuthoringValue {
        string(value, 2..4)
    }
    fn t(fields: Vec<(&str, AuthoringValue)>) -> AuthoringValue {
        AuthoringValue {
            span: 1..8,
            kind: AuthoringValueKind::Table(
                fields.into_iter().map(|(k, v)| (k.into(), v)).collect(),
            ),
        }
    }
    fn a(items: Vec<AuthoringValue>) -> AuthoringValue {
        AuthoringValue {
            span: 1..8,
            kind: AuthoringValueKind::Array(items),
        }
    }
    fn d(family: &str, fields: Vec<(&str, AuthoringValue)>) -> Declaration {
        Declaration {
            family: family.into(),
            value: t(fields),
            modules: Vec::new(),
        }
    }
    fn resource(path: &str, declarations: Vec<Declaration>) -> ResourceStore {
        let mut r = ResourceStore::new(LoadedSource::new(path.into(), "0123456789".into()));
        r.append_authoring(AuthoringResource {
            declarations,
            ..Default::default()
        });
        r
    }
    fn fragments(kind: &str, value: AuthoringValue) -> Vec<ResourceStore> {
        vec![
            resource(
                "object.rs",
                vec![d(
                    "spec-object",
                    vec![
                        ("id", s("REQ")),
                        ("type", s("SOT")),
                        ("values", t(vec![("text", value)])),
                    ],
                )],
            ),
            resource(
                "type.toml",
                vec![d(
                    "spec-object-type",
                    vec![("id", s("SOT")), ("attributes", a(vec![s("AD")]))],
                )],
            ),
            resource(
                "definition.toml",
                vec![d(
                    "attribute-definition",
                    vec![("id", s("AD")), ("key", s("text")), ("datatype", s("DT"))],
                )],
            ),
            resource(
                "datatype.toml",
                vec![d("datatype", vec![("id", s("DT")), ("kind", s(kind))])],
            ),
        ]
    }
    fn fails(resources: Vec<ResourceStore>, expected: &str) -> Vec<Diagnostic> {
        let errors = Store::join(resources)
            .err()
            .expect("must reject invalid authoring");
        assert!(
            errors.iter().any(|e| e.message.contains(expected)),
            "{errors:?}"
        );
        errors
    }

    #[test]
    fn cross_resource_lowering_preserves_every_origin_and_arena_handles() {
        let store = Store::join(fragments("string", s("hello"))).unwrap();
        assert_eq!(
            store
                .sources()
                .iter()
                .map(|s| s.path().to_str().unwrap())
                .collect::<Vec<_>>(),
            ["object.rs", "type.toml", "definition.toml", "datatype.toml"]
        );
        let def_id = store.find("AD").unwrap();
        let def = store.node(def_id).unwrap();
        assert_eq!(def.kind(), NodeKind::AttributeDefinitionString);
        assert_eq!(def.parent(), store.find("SOT"));
        assert_eq!(def.location().path.to_str(), Some("definition.toml"));
        assert_eq!(def.location().span, Some(1..8));
        assert_eq!(
            def.references()[0].location.path.to_str(),
            Some("definition.toml")
        );
        assert_eq!(def.references()[0].location.span, Some(2..4));
        assert_eq!(
            def.attributes()
                .iter()
                .find(|a| a.kind == AttributeKind::Identifier)
                .unwrap()
                .location
                .span,
            Some(2..4)
        );
        assert_eq!(
            store.node(store.find("SOT").unwrap()).unwrap().children()[0].node,
            def_id
        );
        let header = store.node(store.find("DOC-REQIF").unwrap()).unwrap();
        assert_eq!(header.location().span, Some(0..0));
        assert_eq!(header.location().path.to_str(), Some("object.rs"));
        assert_eq!(header.string(AttributeKind::CreationTime), Some(EPOCH));
        assert_eq!(
            store
                .node(store.find("DT").unwrap())
                .unwrap()
                .attribute(AttributeKind::MaxLength),
            Some(&Value::Integer(i64::MAX))
        );
    }

    #[test]
    fn xhtml_is_datatype_driven_and_retains_literal_provenance() {
        let store = Store::join(fragments(
            "xhtml",
            s("<p>AttributeKind &amp; <em>B</em></p>"),
        ))
        .unwrap();
        assert_eq!(store.of_kind(NodeKind::AttributeDefinitionXhtml).count(), 1);
        let (_, value) = store.of_kind(NodeKind::AttributeValueXhtml).next().unwrap();
        assert_eq!(
            value.reference(AssociationKind::Definition),
            store.find("AD")
        );
        assert_eq!(value.children()[0].role, AssociationKind::TheValue);
        let payload = &store.node(value.children()[0].node).unwrap().payloads()[0];
        assert_eq!(
            payload.content,
            "<div xmlns=\"http://www.w3.org/1999/xhtml\"><p>AttributeKind &amp; <em>B</em></p></div>"
        );
        assert_eq!(payload.location.path.to_str(), Some("object.rs"));
        assert_eq!(payload.location.span, Some(2..4));
        let store = Store::join(fragments("string", s("<p>not markup</p>"))).unwrap();
        assert_eq!(store.of_kind(NodeKind::XhtmlContent).count(), 0);
        for bad in [
            "<p>",
            "<script/>",
            "<p xmlns='urn:foreign'/>",
            "<!DOCTYPE p><p/>",
            "<p>&unknown;</p>",
            "<p>&#0;</p>",
            "<p>\u{1}</p>",
            "<p><?bad?></p>",
        ] {
            let errors = fails(fragments("xhtml", s(bad)), "XHTML");
            assert_eq!(errors[0].location.as_ref().unwrap().span, Some(2..4));
            assert_eq!(
                errors[0].location.as_ref().unwrap().path.to_str(),
                Some("object.rs")
            );
        }
        fails(
            fragments("xhtml", scalar(Value::Integer(1), 2..4)),
            "expected string",
        );
    }

    #[test]
    fn primitives_are_inferred_from_model_not_literal_shape() {
        for (name, value, kind) in [
            (
                "boolean",
                scalar(Value::Boolean(true), 2..4),
                NodeKind::AttributeValueBoolean,
            ),
            (
                "integer",
                scalar(Value::Integer(42), 2..4),
                NodeKind::AttributeValueInteger,
            ),
            (
                "real",
                scalar(Value::Float(4.2), 2..4),
                NodeKind::AttributeValueReal,
            ),
            ("date", s(EPOCH), NodeKind::AttributeValueDate),
            ("string", s(EPOCH), NodeKind::AttributeValueString),
        ] {
            let store = Store::join(fragments(name, value)).unwrap();
            assert_eq!(store.of_kind(kind).count(), 1);
        }
        fails(fragments("boolean", s("true")), "requires Boolean");
        fails(
            fragments("integer", scalar(Value::Float(1.5), 2..4)),
            "requires Integer",
        );
        fails(fragments("date", s("not a date")), "RFC3339");
        fails(
            fragments("real", scalar(Value::Float(f64::NAN), 2..4)),
            "finite",
        );
        fails(fragments("enumeration", s("text")), "expected array");
        fails(
            fragments("unknown", s("text")),
            "unsupported authoring datatype",
        );
    }

    #[test]
    fn numeric_bounds_and_accuracy_are_validated() {
        for (kind, min, max, value, expected) in [
            (
                "integer",
                Value::Integer(2),
                Value::Integer(1),
                Value::Integer(1),
                "min must not exceed",
            ),
            (
                "integer",
                Value::Integer(0),
                Value::Integer(2),
                Value::Integer(3),
                "outside datatype bounds",
            ),
            (
                "real",
                Value::Float(0.0),
                Value::Float(2.0),
                Value::Float(-1.0),
                "outside datatype bounds",
            ),
            (
                "real",
                Value::Float(f64::NEG_INFINITY),
                Value::Float(2.0),
                Value::Float(1.0),
                "finite",
            ),
        ] {
            let mut resources = fragments(kind, scalar(value, 2..4));
            let AuthoringValueKind::Table(fields) =
                &mut resources[3].authoring.declarations[0].value.kind
            else {
                unreachable!()
            };
            fields.extend([
                ("min".into(), scalar(min, 2..4)),
                ("max".into(), scalar(max, 2..4)),
            ]);
            fails(resources, expected);
        }
        let mut resources = fragments("real", scalar(Value::Float(1.0), 2..4));
        let AuthoringValueKind::Table(fields) =
            &mut resources[3].authoring.declarations[0].value.kind
        else {
            unreachable!()
        };
        fields.push(("accuracy".into(), scalar(Value::Integer(-1), 2..4)));
        fails(resources, "accuracy must be nonnegative");
    }

    #[test]
    fn ownership_keys_namespace_and_unknown_fields_are_strict() {
        let mut resources = fragments("string", s("value"));
        resources.remove(1);
        fails(resources, "has no owner");
        let mut resources = fragments("string", s("value"));
        resources[1].authoring.declarations.push(d(
            "spec-object-type",
            vec![("id", s("OTHER")), ("attributes", a(vec![s("AD")]))],
        ));
        fails(resources, "exactly one owner");
        let mut resources = fragments("string", s("value"));
        resources[2].authoring.declarations.push(d(
            "attribute-definition",
            vec![("id", s("AD2")), ("key", s("text")), ("datatype", s("DT"))],
        ));
        resources[1].authoring.declarations[0] = d(
            "spec-object-type",
            vec![("id", s("SOT")), ("attributes", a(vec![s("AD"), s("AD2")]))],
        );
        fails(resources, "duplicate attribute key");
        let mut resources = fragments("string", s("value"));
        resources[0]
            .authoring
            .declarations
            .push(d("spec-object", vec![("id", s("DT")), ("type", s("SOT"))]));
        fails(resources, "duplicate identifier");
        let mut resources = fragments("string", s("value"));
        resources[0].authoring.declarations[0] = d(
            "spec-object",
            vec![
                ("id", s("REQ")),
                ("type", s("SOT")),
                ("values", t(vec![("missing", s("value"))])),
            ],
        );
        fails(resources, "unknown attribute key");
        for fields in [
            vec![("id", s("X")), ("id", s("Y"))],
            vec![("id", s("X")), ("typo", s("Y"))],
        ] {
            fails(
                vec![resource("bad", vec![d("spec-object-type", fields)])],
                "authoring",
            );
        }
    }

    #[test]
    fn defaults_merge_by_value_and_explicit_header_wins() {
        let mut resources = fragments("string", s("value"));
        for path in ["defaults1", "defaults2"] {
            resources.push(resource(
                path,
                vec![d(
                    "defaults",
                    vec![
                        ("title", s("Shared")),
                        ("last_change", s("2026-01-01T00:00:00Z")),
                    ],
                )],
            ));
        }
        let store = Store::join(resources).unwrap();
        let header = store.node(store.find("DOC-REQIF").unwrap()).unwrap();
        assert_eq!(header.string(AttributeKind::Title), Some("Shared"));
        assert_eq!(header.string(AttributeKind::ReqIfToolId), Some("cargo-req"));
        assert_eq!(
            header.string(AttributeKind::SourceToolId),
            Some("cargo-req")
        );
        assert_eq!(
            store
                .node(store.find("AD").unwrap())
                .unwrap()
                .string(AttributeKind::LastChange),
            Some("2026-01-01T00:00:00Z")
        );
        let mut resources = fragments("string", s("value"));
        resources.push(resource("a", vec![d("defaults", vec![("title", s("A"))])]));
        resources.push(resource("b", vec![d("defaults", vec![("title", s("B"))])]));
        assert_eq!(
            fails(resources, "conflicting defaults")[0].related[0]
                .path
                .to_str(),
            Some("a")
        );
        let mut resources = fragments("string", s("value"));
        let source = LoadedSource::new("legacy.xml".into(), "".into());
        let mut builder = ResourceBuilder::new(source.clone());
        for event in [
            Event::BeginNode {
                class: NodeClass::Concrete(
                    ReqIfNonAbstractNodeKind::new(NodeKind::Root).expect("concrete kind"),
                ),
                role: None,
            },
            Event::BeginNode {
                class: NodeClass::Concrete(
                    ReqIfNonAbstractNodeKind::new(NodeKind::Header).expect("concrete kind"),
                ),
                role: Some(AssociationKind::Header),
            },
        ] {
            builder.emit_from(&source, event, 0..0).unwrap();
        }
        for (kind, value) in [
            (AttributeKind::Identifier, Value::String("EXPLICIT".into())),
            (AttributeKind::CreationTime, Value::DateTime(EPOCH.into())),
            (AttributeKind::Title, Value::String("Explicit".into())),
            (AttributeKind::ReqIfVersion, Value::String("1.2".into())),
            (
                AttributeKind::ReqIfToolId,
                Value::String("cargo-reqif2".into()),
            ),
            (
                AttributeKind::SourceToolId,
                Value::String("external-authoring-tool".into()),
            ),
        ] {
            builder
                .emit_from(&source, Event::Attribute { kind, value }, 0..0)
                .unwrap();
        }
        for _ in 0..2 {
            builder.emit_from(&source, Event::EndNode, 0..0).unwrap();
        }
        resources.push(builder.finish().unwrap());
        let store = Store::join(resources).unwrap();
        assert!(store.find("DOC-REQIF").is_none());
        let header = store.node(store.find("EXPLICIT").unwrap()).unwrap();
        assert_eq!(
            header.string(AttributeKind::ReqIfToolId),
            Some("cargo-reqif2")
        );
        assert_eq!(
            header.string(AttributeKind::SourceToolId),
            Some("external-authoring-tool")
        );
        assert_eq!(store.sources().len(), 5);
    }

    fn annotated() -> Vec<ResourceStore> {
        let mut resources = fragments("string", s("requirement"));
        resources[0]
            .authoring
            .declarations
            .push(candidate("implements"));
        resources.push(resource(
            "coverage.toml",
            vec![
                d(
                    "attribute-definition",
                    vec![
                        ("id", s("TARGET")),
                        ("key", s("target")),
                        ("datatype", s("DT")),
                    ],
                ),
                d(
                    "attribute-definition",
                    vec![
                        ("id", s("EVIDENCE")),
                        ("key", s("evidence")),
                        ("datatype", s("DT")),
                    ],
                ),
                d(
                    "attribute-definition",
                    vec![("id", s("KIND")), ("key", s("kind")), ("datatype", s("DT"))],
                ),
                d(
                    "spec-object-type",
                    vec![
                        ("id", s("COVERAGE")),
                        ("attributes", a(vec![s("TARGET"), s("EVIDENCE"), s("KIND")])),
                    ],
                ),
                d(
                    "annotations",
                    vec![(
                        "implements",
                        t(vec![
                            (
                                "macros",
                                a(vec![s("implements"), s("coverage_demo_macros::implements")]),
                            ),
                            ("type", s("COVERAGE")),
                            ("target", s("target")),
                            ("evidence", s("evidence")),
                            ("values", t(vec![("kind", s("implementation"))])),
                        ]),
                    )],
                ),
            ],
        ));
        resources
    }

    #[test]
    fn annotation_profiles_and_stable_identifiers() {
        let store = Store::join(annotated()).unwrap();
        let coverage = store
            .of_kind(NodeKind::SpecObject)
            .map(|(_, n)| n)
            .find(|n| n.string(AttributeKind::Identifier) != Some("REQ"))
            .unwrap();
        let values = coverage
            .children()
            .iter()
            .filter(|c| c.role == AssociationKind::Values)
            .map(|c| {
                store
                    .node(c.node)
                    .unwrap()
                    .string(AttributeKind::TheValue)
                    .unwrap()
            })
            .collect::<Vec<_>>();
        assert!(values.contains(&"REQ"));
        assert!(values.contains(&"object.rs::module::function"));
        assert!(values.contains(&"implementation"));
        let configured = coverage
            .children()
            .iter()
            .map(|c| store.node(c.node).unwrap())
            .find(|n| n.string(AttributeKind::TheValue) == Some("implementation"))
            .unwrap();
        assert_eq!(configured.location().path.to_str(), Some("coverage.toml"));
        assert_eq!(configured.attributes()[0].location.span, Some(2..4));
        assert_eq!(
            coverage.references()[0].location.path.to_str(),
            Some("coverage.toml")
        );
        let mut resources = annotated();
        let annotation = resources[0].authoring.declarations[1].clone();
        resources[0].authoring.declarations.push(annotation);
        fails(resources, "duplicate generated identifier");
    }

    #[test]
    fn annotation_profiles_accept_enumeration_values() {
        let mut resources = annotated();
        let declarations = &mut resources.last_mut().unwrap().authoring.declarations;
        declarations.push(d(
            "datatype",
            vec![
                ("id", s("STATUS-DT")),
                ("kind", s("enumeration")),
                (
                    "specified_values",
                    a(vec![t(vec![
                        ("id", s("STATUS-ACTIVE")),
                        ("key", scalar(Value::Integer(1), 2..4)),
                        ("other_content", s("")),
                    ])]),
                ),
            ],
        ));
        declarations.push(d(
            "attribute-definition",
            vec![
                ("id", s("STATUS")),
                ("key", s("status")),
                ("datatype", s("STATUS-DT")),
                ("multi_valued", scalar(Value::Boolean(false), 2..4)),
            ],
        ));
        declarations[3] = d(
            "spec-object-type",
            vec![
                ("id", s("COVERAGE")),
                (
                    "attributes",
                    a(vec![s("TARGET"), s("EVIDENCE"), s("KIND"), s("STATUS")]),
                ),
            ],
        );
        declarations[4] = d(
            "annotations",
            vec![(
                "implements",
                t(vec![
                    ("macros", a(vec![s("implements")])),
                    ("type", s("COVERAGE")),
                    ("target", s("target")),
                    ("evidence", s("evidence")),
                    (
                        "values",
                        t(vec![
                            ("kind", s("implementation")),
                            ("status", a(vec![s("STATUS-ACTIVE")])),
                        ]),
                    ),
                ]),
            )],
        );

        let store = Store::join(resources).unwrap();
        let generated = store
            .of_kind(NodeKind::SpecObject)
            .find(|(_, node)| node.string(AttributeKind::Identifier) != Some("REQ"))
            .unwrap()
            .1;
        let value = generated
            .children()
            .iter()
            .map(|child| store.node(child.node).unwrap())
            .find(|value| value.kind() == NodeKind::AttributeValueEnumeration)
            .unwrap();
        assert_eq!(
            value.reference(AssociationKind::Definition),
            store.find("STATUS")
        );
        assert_eq!(
            value.reference(AssociationKind::Values),
            store.find("STATUS-ACTIVE")
        );
    }

    fn candidate(path: &str) -> Declaration {
        d(
            "annotation-use",
            vec![
                ("path", s(path)),
                ("item", s("module::function")),
                ("target", s("REQ")),
            ],
        )
    }

    fn traced(profile_fields: Vec<(&str, AuthoringValue)>) -> Vec<ResourceStore> {
        let mut resources = annotated();
        resources[0].authoring.declarations[1] = candidate("coverage_demo_macros::implements");
        resources[4].authoring.declarations[4] =
            d("annotations", vec![("implementation", t(profile_fields))]);
        resources[4].authoring.declarations.extend([
            d(
                "spec-relation-type",
                vec![
                    ("id", s("SRT-IMPLEMENTS")),
                    ("attributes", a(vec![s("REL-KIND")])),
                ],
            ),
            d(
                "attribute-definition",
                vec![
                    ("id", s("REL-KIND")),
                    ("key", s("kind")),
                    ("datatype", s("DT")),
                ],
            ),
        ]);
        resources
    }

    fn relation_profile() -> Vec<(&'static str, AuthoringValue)> {
        vec![
            (
                "macros",
                a(vec![s("implements"), s("coverage_demo_macros::implements")]),
            ),
            ("type", s("COVERAGE")),
            ("relation_type", s("SRT-IMPLEMENTS")),
            ("values", t(vec![("kind", s("implementation"))])),
            ("relation_values", t(vec![("kind", s("trace"))])),
        ]
    }

    #[test]
    fn candidates_are_exact_opt_in_bindings_and_do_not_generate_headers() {
        for path in [
            "implements",
            "tests",
            "other::implements",
            "::coverage_demo_macros::implements",
        ] {
            let mut ignored = candidate(path);
            ignored.value = t(vec![("path", s(path)), ("error", s("malformed candidate"))]);
            let resolved = resolve(vec![resource("ignored.rs", vec![ignored])]).unwrap();
            assert!(resolved.is_empty());
        }
        let mut resources = traced(relation_profile());
        resources[0].authoring.declarations[1] = candidate("other::implements");
        assert_eq!(
            Store::join(resources)
                .unwrap()
                .of_kind(NodeKind::SpecObject)
                .count(),
            1
        );

        for (path, error_span, expected_span) in [
            ("implements", 2..4, 2..4),
            ("coverage_demo_macros::implements", 0..0, 1..8),
        ] {
            let mut resources = traced(relation_profile());
            resources[0].authoring.declarations[1] = d(
                "annotation-use",
                vec![
                    ("path", s(path)),
                    ("error", string("malformed candidate", error_span)),
                ],
            );
            let errors = fails(resources, "malformed candidate");
            assert_eq!(
                errors[0].location.as_ref().unwrap().path.to_str(),
                Some("object.rs")
            );
            assert_eq!(
                errors[0].location.as_ref().unwrap().span,
                Some(expected_span)
            );
        }
    }

    #[test]
    fn source_hierarchy_retains_registered_candidates_after_discarding_its_requester() {
        let mut resources = traced(relation_profile());
        let annotation = resources[0].authoring.declarations.pop().unwrap();
        let mut evidence = resource("evidence.rs", vec![annotation]);
        evidence.set_source_origin(SourceResource {
            package: "demo".into(),
            kind: SourceResourceKind::Rust,
            path: "evidence.rs".into(),
        });
        resources.insert(1, evidence);
        let mut ignored = resource("ignored.rs", vec![candidate("derive")]);
        ignored.request_source_hierarchy(SourceHierarchy {
            name: "demo".into(),
        });
        resources.insert(0, ignored);

        let store = Store::join(resources).unwrap();
        assert_eq!(
            store
                .sources()
                .iter()
                .map(|source| source.path().to_str().unwrap())
                .collect::<Vec<_>>(),
            [
                "object.rs",
                "evidence.rs",
                "type.toml",
                "definition.toml",
                "datatype.toml",
                "coverage.toml"
            ]
        );
        let header = store.node(store.find("DOC-REQIF").unwrap()).unwrap();
        assert_eq!(header.location().path.to_str(), Some("object.rs"));
        let (_, relation) = store.of_kind(NodeKind::SpecRelation).next().unwrap();
        let evidence_id = relation.reference(AssociationKind::Source).unwrap();
        let evidence = store.node(evidence_id).unwrap();
        assert_eq!(evidence.location().path.to_str(), Some("evidence.rs"));
        assert_eq!(evidence.location().span, Some(1..8));
        assert!(
            store
                .of_kind(NodeKind::SpecHierarchy)
                .any(|(_, node)| node.reference(AssociationKind::Object) == Some(evidence_id))
        );
    }

    #[test]
    fn registered_paths_and_unused_relation_profiles_are_validated() {
        for paths in [
            vec![""],
            vec!["::implements"],
            vec!["x::"],
            vec!["x::::y"],
            vec!["x-y"],
            vec!["x y"],
            vec!["1x"],
            vec!["_"],
            vec!["x::<T>"],
            vec!["implements", "implements"],
        ] {
            let mut fields = relation_profile();
            fields[0].1 = a(paths.iter().map(|path| s(path)).collect());
            let mut resources = traced(fields);
            resources[0].authoring.declarations.pop();
            fails(
                resources,
                if paths.len() == 2 {
                    "duplicate annotation macro"
                } else {
                    "invalid annotation macro path"
                },
            );
        }
        let mut resources = traced(relation_profile());
        resources.push(resource(
            "duplicate.toml",
            vec![d("annotations", vec![("other", t(relation_profile()))])],
        ));
        fails(resources, "duplicate annotation macro");
        for (key, value, expected) in [
            ("relation_type", s("SOT"), "must name a SpecRelationType"),
            (
                "relation_type",
                s("MISSING"),
                "must name a SpecRelationType",
            ),
            ("type", s("SRT-IMPLEMENTS"), "must name a SpecObjectType"),
            (
                "relation_values",
                t(vec![("target", s("x"))]),
                "unknown attribute key",
            ),
            (
                "relation_values",
                t(vec![("kind", scalar(Value::Integer(1), 6..7))]),
                "requires String",
            ),
            (
                "relation_values",
                t(vec![("kind", t(vec![]))]),
                "expected scalar",
            ),
        ] {
            for used in [false, true] {
                let mut fields = relation_profile();
                fields.iter_mut().find(|(k, _)| *k == key).unwrap().1 = value.clone();
                let mut resources = traced(fields);
                if !used {
                    resources[0].authoring.declarations.pop();
                }
                let errors = fails(resources, expected);
                assert_eq!(
                    errors[0].location.as_ref().unwrap().path.to_str(),
                    Some("coverage.toml")
                );
            }
        }
        let mut fields = relation_profile();
        fields.retain(|(key, _)| *key != "relation_type");
        fails(traced(fields), "relation_values requires relation_type");
        for missing in ["target", "evidence"] {
            let mut fields = vec![
                ("type", s("COVERAGE")),
                ("target", s("target")),
                ("evidence", s("evidence")),
            ];
            fields.retain(|(key, _)| *key != missing);
            fails(
                traced(fields),
                &format!("missing authoring field {missing:?}"),
            );
        }
    }

    #[test]
    fn generated_relations_and_locators_preserve_identity_and_provenance() {
        let mut primary_ids = Vec::new();
        for newline in [false, true] {
            let mut resources = traced(relation_profile());
            resources[0].source = LoadedSource::new(
                "src/a b#%\u{e9}.rs".into(),
                if newline {
                    "\n0123456789"
                } else {
                    "0123456789"
                }
                .into(),
            );
            if newline {
                resources[0].authoring.declarations[1].value.span = 2..9;
            }
            let store = Store::join(resources).unwrap();
            let (rel_id, relation) = store.of_kind(NodeKind::SpecRelation).next().unwrap();
            let evidence_id = relation.reference(AssociationKind::Source).unwrap();
            let evidence = store.node(evidence_id).unwrap();
            assert_eq!(
                relation.reference(AssociationKind::Target),
                store.find("REQ")
            );
            assert_eq!(
                relation.reference(AssociationKind::Type),
                store.find("SRT-IMPLEMENTS")
            );
            assert_eq!(
                evidence.reference(AssociationKind::Type),
                store.find("COVERAGE")
            );
            let ids = [evidence, relation]
                .map(|n| n.string(AttributeKind::Identifier).unwrap().to_owned());
            assert!(ids[0].starts_with("C_"));
            assert!(ids[1].starts_with("R_"));
            primary_ids.push(ids);
            for (id, node) in [(evidence_id, evidence), (rel_id, relation)] {
                let alt = node
                    .children()
                    .iter()
                    .find(|c| c.role == AssociationKind::AlternativeId)
                    .unwrap();
                let alt = store.node(alt.node).unwrap();
                let locator = "reqif-rust:module::function";
                assert_eq!(alt.string(AttributeKind::Identifier), Some(locator));
                assert_eq!(alt.parent(), Some(id));
                assert_eq!(alt.location(), node.location());
                assert!(store.find(locator).is_none());
            }
            let value = relation
                .children()
                .iter()
                .find(|c| c.role == AssociationKind::Values)
                .unwrap();
            let value = store.node(value.node).unwrap();
            assert_eq!(value.string(AttributeKind::TheValue), Some("trace"));
            assert_eq!(value.location().path.to_str(), Some("coverage.toml"));
            assert_eq!(
                value.reference(AssociationKind::Definition),
                store.find("REL-KIND")
            );
        }
        assert_eq!(primary_ids[0], primary_ids[1]);
        for reverse in [false, true] {
            let mut resources = traced(relation_profile());
            let mut generated_target = candidate("implements");
            generated_target.value = t(vec![
                ("path", s("implements")),
                ("item", s("other")),
                (
                    "target",
                    s(&stable_id(
                        "C",
                        &["implementation", "object.rs::module::function", "REQ"],
                    )),
                ),
            ]);
            resources[0].authoring.declarations.push(generated_target);
            if reverse {
                resources[0].authoring.declarations.reverse();
            }
            fails(resources, "must name a declared SpecObject");
        }
    }

    #[test]
    fn source_locators_check_original_utf8_spans_and_encode_paths() {
        let source = LoadedSource::new("./a b/%#?:\u{e9}.rs".into(), "a\r\n\u{e9}x\n".into());
        assert_eq!(
            source_locator(&source, 5..6).unwrap(),
            "reqif-source:./a%20b/%25%23%3F%3A%C3%A9.rs#L2:C2"
        );
        assert!(source_locator(&source, 7..7).unwrap().ends_with("#L3:C1"));
        for span in [4..5, 0..4, 0..100, Range { start: 5, end: 3 }] {
            let error = source_locator(&source, span.clone()).unwrap_err();
            assert_eq!(error.location.unwrap().span, Some(span));
        }
    }

    #[test]
    fn source_locator_uses_the_separate_locator_path() {
        let source =
            LoadedSource::new("/tmp/project/member/src/lib.rs".into(), "#[reqif]\n".into())
                .with_locator_path("member/src/lib.rs".into());

        assert_eq!(
            source_locator(&source, 0..0).unwrap(),
            "reqif-source:member/src/lib.rs#L1:C1"
        );
    }

    #[test]
    fn rust_item_locators_encode_only_lexical_context() {
        assert_eq!(
            rust_item_locator("module::Type<T>::méthod"),
            "reqif-rust:module::Type%3CT%3E::m%C3%A9thod"
        );
    }

    #[test]
    fn compact_alternative_ids_are_model_containment_not_global_identifiers() {
        for alternative in [
            s("external:anything"),
            t(vec![("identifier", s("external:anything"))]),
        ] {
            let mut resources = fragments("string", s("ok"));
            let AuthoringValueKind::Table(fields) =
                &mut resources[0].authoring.declarations[0].value.kind
            else {
                unreachable!()
            };
            fields.push(("alternative_id".into(), alternative));
            let store = Store::join(resources).unwrap();
            assert_eq!(store.of_kind(NodeKind::AlternativeId).count(), 1);
            let alt = store.of_kind(NodeKind::AlternativeId).next().unwrap().1;
            assert_eq!(
                alt.string(AttributeKind::Identifier),
                Some("external:anything")
            );
            assert_eq!(alt.parent(), store.find("REQ"));
            assert!(store.find("external:anything").is_none());
        }
        for alternative in [
            t(vec![]),
            t(vec![("identifier", s("x")), ("extra", s("x"))]),
            scalar(Value::Integer(1), 2..4),
        ] {
            let mut resources = fragments("string", s("ok"));
            let AuthoringValueKind::Table(fields) =
                &mut resources[0].authoring.declarations[0].value.kind
            else {
                unreachable!()
            };
            fields.push(("alternative_id".into(), alternative));
            assert!(Store::join(resources).is_err());
        }
    }

    #[test]
    fn alternative_ids_apply_to_all_compact_identifiable_families() {
        let mut resources = fragments("string", s("ok"));
        resources.push(resource(
            "structure",
            vec![
                d("specification-type", vec![("id", s("ST"))]),
                d("specification", vec![("id", s("SPEC")), ("type", s("ST"))]),
                d("spec-relation-type", vec![("id", s("RT"))]),
                d(
                    "spec-relation",
                    vec![
                        ("id", s("REL")),
                        ("type", s("RT")),
                        ("source", s("REQ")),
                        ("target", s("REQ")),
                    ],
                ),
                d("relation-group-type", vec![("id", s("GT"))]),
            ],
        ));
        for resource in &mut resources {
            for declaration in &mut resource.authoring.declarations {
                let AuthoringValueKind::Table(fields) = &mut declaration.value.kind else {
                    unreachable!()
                };
                // AttributeKind shared external identifier must neither collide nor replace
                // the globally indexed identifiers of its owners.
                fields.push(("alternative_id".into(), t(vec![("identifier", s("REQ"))])));
            }
        }
        let store = Store::join(resources).unwrap();
        assert_eq!(store.of_kind(NodeKind::AlternativeId).count(), 9);
        assert_eq!(
            store.node(store.find("REQ").unwrap()).unwrap().kind(),
            NodeKind::SpecObject
        );
        for (_, node) in store.of_kind(NodeKind::AlternativeId) {
            let owner = store.node(node.parent().unwrap()).unwrap();
            assert!(owner.kind().is_a(NodeKind::Identifiable));
            assert_eq!(node.string(AttributeKind::Identifier), Some("REQ"));
        }
    }

    #[test]
    fn relation_profiles_validate_optional_legacy_keys_even_when_unused() {
        for used in [false, true] {
            for (extra, expected) in [
                (
                    vec![("target", s("missing"))],
                    Some("unknown annotation attribute key"),
                ),
                (
                    vec![("target", s("target")), ("evidence", s("target"))],
                    Some("duplicate annotation attribute key"),
                ),
                (
                    vec![("target", s("kind"))],
                    Some("duplicate annotation attribute key"),
                ),
                (vec![("target", s("target"))], None),
                (vec![("evidence", s("evidence"))], None),
            ] {
                let mut fields = relation_profile();
                fields.extend(extra);
                let mut resources = traced(fields);
                if !used {
                    resources[0].authoring.declarations.pop();
                }
                if let Some(expected) = expected {
                    fails(resources, expected);
                } else {
                    let store = Store::join(resources).unwrap();
                    assert_eq!(
                        store.of_kind(NodeKind::SpecRelation).count(),
                        usize::from(used)
                    );
                }
            }
        }
    }

    #[test]
    fn unused_profile_literals_obey_declared_types_and_constraints() {
        for (kind, value, constraint, expected) in [
            (
                "string",
                scalar(Value::Integer(1), 6..7),
                None,
                "requires String",
            ),
            ("boolean", s("true"), None, "requires Boolean"),
            (
                "integer",
                scalar(Value::Float(1.5), 6..7),
                None,
                "requires Integer",
            ),
            ("date", s("2026-02-30T00:00:00Z"), None, "RFC3339"),
            (
                "real",
                scalar(Value::Float(f64::INFINITY), 6..7),
                None,
                "finite",
            ),
            (
                "integer",
                scalar(Value::Integer(3), 6..7),
                Some(("max", Value::Integer(2))),
                "outside datatype bounds",
            ),
            (
                "real",
                scalar(Value::Integer(-1), 6..7),
                Some(("min", Value::Float(0.0))),
                "outside datatype bounds",
            ),
            (
                "string",
                s("too long"),
                Some(("max_length", Value::Integer(2))),
                "exceeds max_length",
            ),
            ("xhtml", s("<p>"), None, "XHTML"),
        ] {
            for legacy_datatype in [false, true] {
                let mut resources = annotated();
                resources[0]
                    .authoring
                    .declarations
                    .retain(|declaration| declaration.family != "annotation-use");
                resources[4].authoring.declarations[2] = d(
                    "attribute-definition",
                    vec![
                        ("id", s("KIND")),
                        ("key", s("kind")),
                        ("datatype", s("PROFILE-DT")),
                    ],
                );
                resources[4].authoring.declarations[4] = d(
                    "annotations",
                    vec![(
                        "implements",
                        t(vec![
                            ("type", s("COVERAGE")),
                            ("target", s("target")),
                            ("evidence", s("evidence")),
                            ("values", t(vec![("kind", value.clone())])),
                        ]),
                    )],
                );
                let mut fields = vec![("id", s("PROFILE-DT")), ("kind", s(kind))];
                if let Some((key, value)) = &constraint {
                    fields.push((key, scalar(value.clone(), 2..4)));
                }
                let datatype = resource("profile-datatype", vec![d("datatype", fields)]);
                resources.push(if legacy_datatype {
                    resolve(vec![datatype]).unwrap().pop().unwrap()
                } else {
                    datatype
                });
                let errors = fails(resources, expected);
                assert_eq!(
                    errors[0].location.as_ref().unwrap().path.to_str(),
                    Some("coverage.toml")
                );
                assert_eq!(
                    errors[0].location.as_ref().unwrap().span,
                    Some(value.span.clone())
                );
            }
        }
        let mut resources = annotated();
        resources[0]
            .authoring
            .declarations
            .retain(|declaration| declaration.family != "annotation-use");
        let store = Store::join(resources).unwrap();
        assert_eq!(store.of_kind(NodeKind::SpecObject).count(), 1);
        assert!(store.find("PROFILE").is_none());
    }

    #[test]
    fn unused_profile_enumerations_obey_the_ordinary_selection_rules() {
        let datatype = |id, entries: &[&str]| {
            d(
                "datatype",
                vec![
                    ("id", s(id)),
                    ("kind", s("enumeration")),
                    (
                        "specified_values",
                        a(entries
                            .iter()
                            .enumerate()
                            .map(|(index, id)| {
                                t(vec![
                                    ("id", s(id)),
                                    ("key", scalar(Value::Integer(index as i64), 2..4)),
                                    ("other_content", s("")),
                                ])
                            })
                            .collect()),
                    ),
                ],
            )
        };
        for field in ["values", "relation_values"] {
            for legacy_datatypes in [false, true] {
                for (selection, multi_valued, expected) in [
                    (&["MISSING"][..], false, Some("missing EnumValue reference")),
                    (&["DT"][..], false, Some("wrong kind")),
                    (&["FOREIGN"][..], false, Some("does not belong")),
                    (
                        &["OPEN", "OPEN"][..],
                        true,
                        Some("duplicate enumeration value"),
                    ),
                    (
                        &["OPEN", "CLOSED"][..],
                        false,
                        Some("single-valued enumeration"),
                    ),
                    (&["OPEN"][..], false, None),
                    (&["OPEN", "CLOSED"][..], true, None),
                ] {
                    let selections = selection
                        .iter()
                        .enumerate()
                        .map(|(index, id)| string(*id, (5 + index)..(6 + index)))
                        .collect();
                    let attributes = |selected_field| {
                        a(if field == selected_field {
                            vec![s("AD")]
                        } else {
                            Vec::new()
                        })
                    };
                    let profile = resource(
                        "profile.toml",
                        vec![d(
                            "annotations",
                            vec![(
                                "trace",
                                t(vec![
                                    ("macros", a(vec![s("trace")])),
                                    ("type", s("OBJECT")),
                                    ("relation_type", s("RELATION")),
                                    (field, t(vec![("status", a(selections))])),
                                ]),
                            )],
                        )],
                    );
                    let types = resource(
                        "types.toml",
                        vec![
                            d(
                                "attribute-definition",
                                vec![
                                    ("id", s("AD")),
                                    ("key", s("status")),
                                    ("datatype", s("DT")),
                                    ("multi_valued", scalar(Value::Boolean(multi_valued), 2..4)),
                                ],
                            ),
                            d(
                                "spec-object-type",
                                vec![("id", s("OBJECT")), ("attributes", attributes("values"))],
                            ),
                            d(
                                "spec-relation-type",
                                vec![
                                    ("id", s("RELATION")),
                                    ("attributes", attributes("relation_values")),
                                ],
                            ),
                        ],
                    );
                    let status = resource("status.toml", vec![datatype("DT", &["OPEN", "CLOSED"])]);
                    let foreign =
                        resource("foreign.toml", vec![datatype("OTHER-DT", &["FOREIGN"])]);
                    let datatypes = if legacy_datatypes {
                        resolve(vec![status, foreign]).unwrap()
                    } else {
                        vec![status, foreign]
                    };
                    let mut resources = vec![profile, types];
                    resources.extend(datatypes);
                    if let Some(expected) = expected {
                        let errors = fails(resources, expected);
                        let at = errors[0].location.as_ref().unwrap();
                        assert_eq!(at.path.to_str(), Some("profile.toml"));
                        let start = 4 + selection.len();
                        assert_eq!(at.span, Some(start..start + 1));
                    } else {
                        let store = Store::join(resources).unwrap();
                        for kind in [
                            NodeKind::SpecObject,
                            NodeKind::SpecRelation,
                            NodeKind::AttributeValueEnumeration,
                        ] {
                            assert_eq!(store.of_kind(kind).count(), 0, "{kind:?}");
                        }
                        assert!(store.find("PROFILE").is_none());
                        assert!(store.find("OPEN").is_some());
                    }
                }
            }
        }
    }

    #[test]
    fn annotation_targets_cannot_depend_on_annotation_order() {
        let generated = stable_id("C", &["implements", "object.rs::module::function", "REQ"]);
        let mut resources = annotated();
        resources[0].authoring.declarations.push(d(
            "annotation-use",
            vec![
                ("path", s("implements")),
                ("item", s("other")),
                ("target", s(&generated)),
            ],
        ));
        let errors = fails(resources, "must name a declared SpecObject");
        assert_eq!(errors[0].location.as_ref().unwrap().span, Some(2..4));
    }

    #[test]
    fn unused_configuration_and_disallowed_fields_are_not_ignored() {
        for (key, value, expected) in [
            ("min", scalar(Value::Integer(0), 2..4), "unknown default"),
            (
                "max_length",
                scalar(Value::Integer(-1), 2..4),
                "invalid default",
            ),
            ("creation_time", s("not a date"), "RFC3339"),
            ("last_change", s("2026-02-30T00:00:00Z"), "RFC3339"),
            ("identifier", s("not an NCName"), "NCName"),
            (
                "title",
                scalar(Value::Boolean(true), 2..4),
                "invalid default",
            ),
        ] {
            // Already-lowered data supplies a header, so header defaults are unused.
            let mut resources = resolve(fragments("string", s("ok"))).unwrap();
            resources.push(resource(
                "defaults",
                vec![d("defaults", vec![(key, value)])],
            ));
            fails(resources, expected);
        }
        for fields in [
            vec![
                ("type", s("COVERAGE")),
                ("target", s("target")),
                ("evidence", s("evidence")),
                ("typo", s("x")),
            ],
            vec![
                ("type", s("COVERAGE")),
                ("target", s("target")),
                ("evidence", s("evidence")),
                ("values", t(vec![("missing", s("x"))])),
            ],
            vec![
                ("type", s("COVERAGE")),
                ("target", s("target")),
                ("evidence", s("target")),
            ],
            vec![
                ("type", s("COVERAGE")),
                ("target", s("target")),
                ("evidence", s("evidence")),
                ("values", t(vec![("kind", s("x")), ("kind", s("x"))])),
            ],
        ] {
            let mut resources = annotated();
            resources[0]
                .authoring
                .declarations
                .retain(|declaration| declaration.family != "annotation-use");
            resources[4].authoring.declarations[4] =
                d("annotations", vec![("implements", t(fields))]);
            assert!(Store::join(resources).is_err());
        }
        for (family, field, value) in [
            ("spec-object-type", "values", t(vec![])),
            ("relation-group-type", "values", t(vec![])),
            ("spec-object", "attributes", a(vec![])),
            ("datatype", "values", t(vec![])),
        ] {
            let mut fields = vec![("id", s("BAD")), (field, value)];
            if family == "datatype" {
                fields.push(("kind", s("string")));
            }
            let mut resources = fragments("string", s("ok"));
            resources.push(resource("bad", vec![d(family, fields)]));
            fails(resources, "unknown authoring field");
        }
    }

    #[test]
    fn generated_ids_use_bounded_domain_separated_uuid_v5() {
        let parts = [
            "implementation",
            "src/caf\u{e9}.rs::module::function",
            "REQ",
        ];
        let golden = "C_1a36f4c9-ac07-5557-aaf6-c6f14cfff44b";
        assert_eq!(stable_id("C", &parts), golden);
        assert_eq!(stable_id("C", &parts), stable_id("C", &parts));
        assert_ne!(stable_id("C", &["ab", "c"]), stable_id("C", &["a", "bc"]));
        assert_ne!(stable_id("C", &[]), stable_id("C", &[""]));
        assert_ne!(stable_id("C", &["a"]), stable_id("C", &["a", ""]));
        assert_ne!(stable_id("C", &parts)[2..], stable_id("R", &parts)[2..]);
        assert_ne!(stable_id("C", &parts)[2..], stable_id("H", &parts)[2..]);
        let long_path = "long/path/\u{e9}/".repeat(10_000);
        for prefix in ["C", "R", "H"] {
            for components in [&parts[..], &["implementation", &long_path, "REQ"][..]] {
                let id = stable_id(prefix, components);
                assert_eq!(id.len(), 38);
                assert!(id.starts_with(&format!("{prefix}_")));
                let uuid = uuid::Uuid::parse_str(&id[2..]).unwrap();
                assert_eq!(uuid.get_version_num(), 5);
                assert_eq!(uuid.get_variant(), uuid::Variant::RFC4122);
            }
        }
        assert_eq!(
            item_id("IMPL-FN", "addition::Adder::add"),
            Some("IMPL-FN-ADD".into())
        );
        assert_eq!(
            item_id("TST", "addition::adds_without_overflow"),
            Some("TST-ADDS_WITHOUT_OVERFLOW".into())
        );
        assert_eq!(item_id("TST", ""), None);
    }

    #[test]
    fn hierarchy_ids_are_stable_collision_checked_and_keep_child_provenance() {
        let inputs = || {
            let mut resources = fragments("string", s("ok"));
            resources.push(resource(
                "spec",
                vec![d(
                    "specification",
                    vec![
                        ("id", s("SPEC")),
                        (
                            "children",
                            a(vec![string("REQ", 5..7), string("REQ", 8..9)]),
                        ),
                    ],
                )],
            ));
            resources
        };
        let first = Store::join(inputs()).unwrap();
        let ids = first
            .of_kind(NodeKind::SpecHierarchy)
            .map(|(_, n)| n.string(AttributeKind::Identifier).unwrap().to_owned())
            .collect::<Vec<_>>();
        assert_ne!(ids[0], ids[1]);
        let mut resources = inputs();
        resources.reverse();
        let second = Store::join(resources).unwrap();
        for (index, id) in ids.iter().enumerate() {
            let node = second.node(second.find(id).unwrap()).unwrap();
            assert_eq!(node.location().path.to_str(), Some("spec"));
            assert_eq!(
                node.location().span,
                Some(if index == 0 { 5..7 } else { 8..9 })
            );
            assert_eq!(node.references()[0].location, *node.location());
        }
        let mut resources = inputs();
        resources.push(resource(
            "collision",
            vec![d("spec-object-type", vec![("id", s(&ids[0]))])],
        ));
        fails(resources, "duplicate identifier");
        assert_ne!(stable_id("H", &["a", "bc"]), stable_id("H", &["ab", "c"]));
    }

    #[test]
    fn specification_children_and_relations_resolve_across_resources() {
        let mut resources = fragments("string", s("value"));
        resources.push(resource(
            "structure",
            vec![
                d("specification-type", vec![("id", s("ST"))]),
                d(
                    "specification",
                    vec![
                        ("id", s("SPEC")),
                        ("type", s("ST")),
                        ("children", a(vec![s("REQ")])),
                    ],
                ),
                d("spec-relation-type", vec![("id", s("RT"))]),
                d(
                    "spec-relation",
                    vec![
                        ("id", s("REL")),
                        ("type", s("RT")),
                        ("source", s("REQ")),
                        ("target", s("REQ")),
                    ],
                ),
            ],
        ));
        let store = Store::join(resources).unwrap();
        let hierarchy = store.of_kind(NodeKind::SpecHierarchy).next().unwrap().1;
        assert_eq!(hierarchy.parent(), store.find("SPEC"));
        assert_eq!(
            hierarchy.reference(AssociationKind::Object),
            store.find("REQ")
        );
        assert_eq!(
            store
                .node(store.find("REL").unwrap())
                .unwrap()
                .reference(AssociationKind::Target),
            store.find("REQ")
        );
        let mut resources = fragments("string", s("value"));
        resources.push(resource(
            "bad",
            vec![d(
                "specification",
                vec![("id", s("SPEC")), ("type", s("SOT"))],
            )],
        ));
        fails(resources, "wrong kind");
        let mut resources = fragments("string", s("value"));
        resources.push(resource(
            "minimal",
            vec![d(
                "specification",
                vec![("id", s("SPEC")), ("children", a(vec![s("REQ")]))],
            )],
        ));
        let store = Store::join(resources).unwrap();
        assert_eq!(
            store
                .node(store.find("SPEC").unwrap())
                .unwrap()
                .reference(AssociationKind::Type),
            store.find("REQIF-SPECIFICATION-TYPE")
        );
    }

    #[test]
    fn legacy_datatypes_share_the_authoring_namespace() {
        let mut legacy = resolve(fragments("integer", scalar(Value::Integer(2), 2..4))).unwrap();
        let datatype = legacy.pop().unwrap();
        let mut resources = fragments("integer", scalar(Value::Integer(3), 2..4));
        resources.pop();
        resources.push(datatype);
        assert_eq!(
            Store::join(resources)
                .unwrap()
                .of_kind(NodeKind::AttributeValueInteger)
                .count(),
            1
        );
    }
}
