//! Span-preserving TOML syntax translated into backend-independent model events.
//!
//! Bindings describe authoring spellings, not a second model. The core schema
//! supplies scalar types and association shape; the sink validates instances.

mod bindings;

use std::ops::Range;

use reqif_core::{
    authoring::{
        AuthoringResource, AuthoringValue, AuthoringValueKind, Declaration, add_source_locator,
        source_locator,
    },
    events::{Event, EventSink, NodeClass, OffsetSink, Value},
    loader::ResourceLoader,
    model::{
        kinds::{
            ReqIfAssociationKind as R, ReqIfAttributeKind as A, ReqIfNodeKind as N,
            ReqIfNonAbstractNodeKind, ReqIfValueKind as V,
        },
        schema::ReqIfAssociationSpec,
    },
    source::LoadedSource,
    store::{Diagnostic, ResourceBuilder, ResourceStore},
};
use toml_edit::{Document, Item, TableLike};

/// Loads TOML fragments without resolving cross-resource references.
pub struct TomlLoader;

impl ResourceLoader for TomlLoader {
    fn load(&self, source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
        load(source)
    }
}

/// Builds an unjoined resource from one TOML source.
///
/// Compact declarations retain native values and spans for resolution at join.
/// Authored nodes supporting AlternativeId receive source locators unless explicit.
///
/// # Examples
///
/// Load two compact TOML fragments, then follow a relation whose target is
/// declared in the other fragment. The supplied paths identify the sources in
/// diagnostics and locators; this example keeps both fragments in memory.
///
/// ```
/// use reqif_core::{
///     model::kinds::{ReqIfAssociationKind as R, ReqIfAttributeKind as A},
///     source::LoadedSource,
///     store::{Diagnostic, Store},
/// };
/// use reqif_toml::load;
///
/// fn main() -> Result<(), Vec<Diagnostic>> {
///     let system = load(LoadedSource::new(
///         "system.toml".into(),
///         r#"
/// [reqif]
/// spec-object-type = [{ id = "SOT-REQ" }]
/// spec-relation-type = [{ id = "SRT-REFINES" }]
/// spec-object = [{ id = "REQ-SYSTEM", type = "SOT-REQ" }]
/// "#
///         .into(),
///     ))?;
///     let design = load(LoadedSource::new(
///         "design.toml".into(),
///         r#"
/// [reqif]
/// spec-object = [{ id = "REQ-DESIGN", type = "SOT-REQ" }]
///
/// [[reqif.spec-relation]]
/// id = "REL-REFINES"
/// type = "SRT-REFINES"
/// source = "REQ-DESIGN"
/// target = "REQ-SYSTEM"
/// "#
///         .into(),
///     ))?;
///
///     let store = Store::join(vec![system, design])?;
///     let relation = store
///         .find("REL-REFINES")
///         .and_then(|id| store.node(id))
///         .expect("the relation was declared above");
///     let target = relation
///         .reference(R::Target)
///         .and_then(|id| store.node(id))
///         .expect("the joined relation has a resolved target");
///
///     assert_eq!(target.string(A::Identifier), Some("REQ-SYSTEM"));
///     Ok(())
/// }
/// ```
///
/// # Errors
///
/// Returns diagnostics for invalid TOML or resource construction errors.
/// [`Store::join`](reqif_core::store::Store::join) reports errors that require
/// resolving or validating the assembled document.
pub fn load(source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
    let mut builder = ResourceBuilder::new(source.clone());
    let mut declarations = Vec::new();
    emit_inner(&source, 0, &mut builder, Some(&mut declarations))?;
    let mut resource = builder.finish()?;
    resource.append_authoring(AuthoringResource {
        declarations,
        ..AuthoringResource::default()
    });
    Ok(resource)
}

/// Translates TOML into events without owning or finishing the sink.
/// Compact authoring is unresolved syntax and requires [`load`] and `Store::join`.
/// Raw event emission does not synthesize source locators; use [`load`] for provenance.
pub fn emit(source: &LoadedSource, sink: &mut impl EventSink) -> Result<(), Vec<Diagnostic>> {
    emit_at(source, 0, sink)
}

/// Emits extracted TOML at its byte offset in the original source.
///
/// `source` contains the extracted text and original path. Frontend diagnostics
/// and event spans are translated once; diagnostics returned by the sink already
/// have original-source locations and are forwarded unchanged.
/// No source locators are synthesized from the extracted buffer.
///
/// # Errors
///
/// Returns diagnostics for invalid input, an offset that cannot represent the
/// full source range, or an event rejected by `sink`.
pub fn emit_at(
    source: &LoadedSource,
    offset: usize,
    sink: &mut impl EventSink,
) -> Result<(), Vec<Diagnostic>> {
    if offset.checked_add(source.buffer().len()).is_none() {
        return Err(vec![Diagnostic::at(
            source.path(),
            None,
            format!("TOML fragment range overflows at source offset {offset}"),
        )]);
    }
    emit_inner(source, offset, sink, None)
}

fn emit_inner(
    source: &LoadedSource,
    offset: usize,
    sink: &mut impl EventSink,
    declarations: Option<&mut Vec<Declaration>>,
) -> Result<(), Vec<Diagnostic>> {
    let frontend = Frontend {
        source,
        offset,
        compact: declarations.is_some(),
    };
    let document = Document::parse(source.buffer())
        .map_err(|error| vec![frontend.error(error.span().unwrap_or(0..0), error.message())])?;
    let mut sink = OffsetSink { sink, offset };
    let result = (|| {
        for (key, item) in document.iter() {
            if key != "reqif" {
                return Err(frontend.error(
                    document
                        .as_table()
                        .key(key)
                        .and_then(|key| key.span())
                        .or_else(|| item.span())
                        .unwrap_or(0..0),
                    format!("unknown field `{key}`"),
                ));
            }
        }
        let item = document
            .get("reqif")
            .ok_or_else(|| frontend.error(0..0, "missing field `reqif`"))?;
        let span = item.span().unwrap_or(0..source.buffer().len());
        let table = item
            .as_table_like()
            .ok_or_else(|| frontend.error(span.clone(), "`reqif` must be a TOML table"))?;
        let mut declarations = declarations;
        for (key, item) in table.iter().filter(|(key, _)| compact_family(key)) {
            let field_span = item.span().unwrap_or_else(|| span.clone());
            let Some(declarations) = declarations.as_deref_mut() else {
                return Err(frontend.error(
                    table
                        .key(key)
                        .and_then(|key| key.span())
                        .unwrap_or(field_span),
                    "unresolved compact authoring requires load and Store::join",
                ));
            };
            let value = authoring_item(item, field_span.clone());
            let values = if matches!(key, "defaults" | "annotations" | "declarations") {
                if !matches!(value.kind, AuthoringValueKind::Table(_)) {
                    return Err(frontend.error(field_span, "expected a singleton TOML table"));
                }
                vec![value]
            } else {
                let AuthoringValueKind::Array(values) = value.kind else {
                    return Err(frontend.error(field_span, "expected an array of TOML tables"));
                };
                if let Some(invalid) = values
                    .iter()
                    .find(|value| !matches!(value.kind, AuthoringValueKind::Table(_)))
                {
                    return Err(
                        frontend.error(invalid.span.clone(), "expected a TOML table in array")
                    );
                }
                values
            };
            for value in values {
                let mut declaration = Declaration {
                    family: key.into(),
                    value,
                    modules: Vec::new(),
                };
                // Invalid or unsupported families remain the join resolver's concern.
                add_source_locator(source, &mut declaration)?;
                declarations.push(declaration);
            }
        }
        frontend.node(
            table,
            span,
            NodeClass::Concrete(ReqIfNonAbstractNodeKind::new(N::Root).expect("concrete kind")),
            None,
            &mut sink,
        )
    })();
    result.map_err(|error| vec![error])
}

fn compact_family(key: &str) -> bool {
    matches!(
        key,
        "datatype"
            | "attribute-definition"
            | "spec-object-type"
            | "specification-type"
            | "spec-relation-type"
            | "relation-group-type"
            | "spec-object"
            | "specification"
            | "spec-hierarchy"
            | "spec-relation"
            | "defaults"
            | "annotations"
            | "declarations"
    )
}

fn authoring_item(item: &Item, fallback: Range<usize>) -> AuthoringValue {
    let span = item.span().unwrap_or(fallback);
    let kind = match item {
        Item::Table(table) => AuthoringValueKind::Table(
            table
                .iter()
                .map(|(key, item)| (key.into(), authoring_item(item, span.clone())))
                .collect(),
        ),
        Item::ArrayOfTables(tables) => AuthoringValueKind::Array(
            tables
                .iter()
                .map(|table| {
                    let span = table.span().unwrap_or_else(|| span.clone());
                    AuthoringValue {
                        kind: AuthoringValueKind::Table(
                            table
                                .iter()
                                .map(|(key, item)| (key.into(), authoring_item(item, span.clone())))
                                .collect(),
                        ),
                        span,
                    }
                })
                .collect(),
        ),
        Item::Value(value) => return authoring_value(value, span),
        Item::None => unreachable!("parsed TOML contains no empty items"),
    };
    AuthoringValue { kind, span }
}

fn authoring_value(value: &toml_edit::Value, fallback: Range<usize>) -> AuthoringValue {
    let span = value.span().unwrap_or(fallback);
    let kind = match value {
        toml_edit::Value::String(v) => {
            AuthoringValueKind::Scalar(Value::String(v.value().clone().into()))
        }
        toml_edit::Value::Integer(v) => AuthoringValueKind::Scalar(Value::Integer(*v.value())),
        toml_edit::Value::Float(v) => AuthoringValueKind::Scalar(Value::Float(*v.value())),
        toml_edit::Value::Boolean(v) => AuthoringValueKind::Scalar(Value::Boolean(*v.value())),
        toml_edit::Value::Datetime(v) => {
            AuthoringValueKind::Scalar(Value::DateTime(v.value().to_string().into()))
        }
        toml_edit::Value::Array(values) => AuthoringValueKind::Array(
            values
                .iter()
                .map(|v| authoring_value(v, span.clone()))
                .collect(),
        ),
        toml_edit::Value::InlineTable(table) => AuthoringValueKind::Table(
            table
                .iter()
                .map(|(key, v)| (key.into(), authoring_value(v, span.clone())))
                .collect(),
        ),
    };
    AuthoringValue { kind, span }
}

struct Frontend<'a> {
    source: &'a LoadedSource,
    offset: usize,
    compact: bool,
}

impl Frontend<'_> {
    fn error(&self, span: Range<usize>, message: impl Into<String>) -> Diagnostic {
        Diagnostic::at(
            self.source.path(),
            Some(span.start + self.offset..span.end + self.offset),
            message,
        )
    }

    fn node(
        &self,
        table: &dyn TableLike,
        span: Range<usize>,
        class: NodeClass,
        role: Option<R>,
        sink: &mut impl EventSink,
    ) -> Result<(), Diagnostic> {
        sink.emit(Event::BeginNode { class, role }, span.clone())?;
        for (key, item) in table.iter() {
            if self.compact
                && class
                    == NodeClass::Concrete(
                        ReqIfNonAbstractNodeKind::new(N::Root).expect("concrete kind"),
                    )
                && compact_family(key)
            {
                continue;
            }
            let field_span = item.span().unwrap_or_else(|| span.clone());
            if let Some(attribute) = bindings::attribute(key).and_then(|kind| class.attribute(kind))
            {
                let value = match attribute.datatype {
                    V::String => item.as_str().map(|value| Value::String(value.into())),
                    V::DateTime => item.as_str().map(|value| Value::DateTime(value.into())),
                    V::Boolean => item.as_bool().map(Value::Boolean),
                    V::Integer => item.as_integer().map(Value::Integer),
                    V::Float => item.as_float().map(Value::Float),
                }
                .ok_or_else(|| {
                    self.error(
                        field_span.clone(),
                        format!(
                            "`{key}` expects {:?}{}",
                            attribute.datatype,
                            if attribute.datatype == V::DateTime {
                                " as an RFC3339 string"
                            } else {
                                ""
                            }
                        ),
                    )
                })?;
                sink.emit(
                    Event::Attribute {
                        kind: attribute.kind,
                        value,
                    },
                    field_span,
                )?;
            } else if let Some(association) =
                bindings::role(key).and_then(|role| class.association(role))
            {
                self.association(item, field_span, class, association, sink)?;
            } else {
                let key_span = table
                    .key(key)
                    .and_then(|key| key.span())
                    .unwrap_or(field_span);
                return Err(self.error(key_span, format!("unknown field `{key}` on {class:?}")));
            }
        }
        if self.compact
            && class.association(R::AlternativeId).is_some()
            && !table.contains_key("alternative_id")
        {
            let locator = source_locator(self.source, span.clone())?;
            sink.emit(
                Event::BeginNode {
                    class: NodeClass::Concrete(
                        ReqIfNonAbstractNodeKind::new(N::AlternativeId).expect("concrete kind"),
                    ),
                    role: Some(R::AlternativeId),
                },
                span.clone(),
            )?;
            sink.emit(
                Event::Attribute {
                    kind: A::Identifier,
                    value: Value::String(locator.into()),
                },
                span.clone(),
            )?;
            sink.emit(Event::EndNode, span.clone())?;
        }
        // Each fragment is a balanced root session, including header-only input.
        if class
            == NodeClass::Concrete(ReqIfNonAbstractNodeKind::new(N::Root).expect("concrete kind"))
            && !table.contains_key("content")
        {
            sink.emit(
                Event::BeginNode {
                    class: NodeClass::Concrete(
                        ReqIfNonAbstractNodeKind::new(N::Content).expect("concrete kind"),
                    ),
                    role: Some(R::Content),
                },
                span.clone(),
            )?;
            sink.emit(Event::EndNode, span.clone())?;
        }
        sink.emit(Event::EndNode, span)
    }

    fn association(
        &self,
        item: &Item,
        span: Range<usize>,
        owner: NodeClass,
        association: ReqIfAssociationSpec,
        sink: &mut impl EventSink,
    ) -> Result<(), Diagnostic> {
        if !association.association_type.is_composite() {
            if association.cardinality.max_occurs() == Some(1) {
                let identifier = item
                    .as_str()
                    .ok_or_else(|| self.error(span.clone(), "expected a reference string"))?;
                return sink.emit(
                    Event::Reference {
                        role: association.role,
                        identifier,
                    },
                    span,
                );
            }
            let array = item.as_array().ok_or_else(|| {
                self.error(span.clone(), "expected an array of reference strings")
            })?;
            for value in array.iter() {
                let span = value.span().unwrap_or_else(|| span.clone());
                let identifier = value
                    .as_str()
                    .ok_or_else(|| self.error(span.clone(), "expected a reference string"))?;
                sink.emit(
                    Event::Reference {
                        role: association.role,
                        identifier,
                    },
                    span,
                )?;
            }
            return Ok(());
        }

        // Unresolved definitions cannot select a default's concrete class until
        // join. A discriminator on the contained value supplies that class.
        let target = if owner == NodeClass::UnresolvedAttributeDefinition
            && association.role == R::DefaultValue
        {
            N::AttributeValue
        } else {
            association.target
        };
        if target.is_abstract() && target != N::AttributeDefinition {
            let group = item
                .as_table_like()
                .ok_or_else(|| self.error(span.clone(), "expected a family grouping table"))?;
            for (family, item) in group.iter() {
                let field_span = item.span().unwrap_or_else(|| span.clone());
                let class = bindings::family(target, family).ok_or_else(|| {
                    self.error(
                        group
                            .key(family)
                            .and_then(|key| key.span())
                            .unwrap_or_else(|| field_span.clone()),
                        format!("unknown field `{family}` in {target:?} group"),
                    )
                })?;
                self.children(
                    item,
                    field_span,
                    NodeClass::Concrete(class.try_into().map_err(|_| {
                        self.error(span.clone(), format!("abstract family kind {class:?}"))
                    })?),
                    association,
                    sink,
                )?;
            }
            Ok(())
        } else {
            let class = if target == N::AttributeDefinition {
                NodeClass::UnresolvedAttributeDefinition
            } else {
                NodeClass::Concrete(target.try_into().map_err(|_| {
                    self.error(span.clone(), format!("abstract child kind {target:?}"))
                })?)
            };
            self.children(item, span, class, association, sink)
        }
    }

    fn children(
        &self,
        item: &Item,
        span: Range<usize>,
        class: NodeClass,
        association: ReqIfAssociationSpec,
        sink: &mut impl EventSink,
    ) -> Result<(), Diagnostic> {
        if association.cardinality.max_occurs() == Some(1) {
            let table = item
                .as_table_like()
                .ok_or_else(|| self.error(span.clone(), "expected a singleton TOML table"))?;
            self.node(table, span, class, Some(association.role), sink)
        } else if let Some(tables) = item.as_array_of_tables() {
            for table in tables.iter() {
                self.node(
                    table,
                    table.span().unwrap_or_else(|| span.clone()),
                    class,
                    Some(association.role),
                    sink,
                )?;
            }
            Ok(())
        } else if let Some(array) = item.as_array() {
            for value in array.iter() {
                let span = value.span().unwrap_or_else(|| span.clone());
                let table = value
                    .as_inline_table()
                    .ok_or_else(|| self.error(span.clone(), "expected a TOML table in array"))?;
                self.node(table, span, class, Some(association.role), sink)?;
            }
            Ok(())
        } else {
            Err(self.error(span, "expected an array of TOML tables"))
        }
    }
}
