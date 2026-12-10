//! Schema-driven event construction and the all-or-nothing document boundary.

use std::{collections::BTreeMap, fmt, ops::Range, path::PathBuf};

use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::{
    events::{Event, EventSink, NodeClass, Value},
    model::{
        ReqIfAssociationKind as AssociationKind, ReqIfAttributeKind as AttributeKind,
        ReqIfCardinality, ReqIfNodeKind as NodeKind, ReqIfNonAbstractNodeKind,
        ReqIfPayloadKind as PayloadKind,
    },
    source::LoadedSource,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    pub path: PathBuf,
    pub span: Option<Range<usize>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    pub location: Option<Location>,
    pub related: Vec<Location>,
}

impl Diagnostic {
    pub fn at(
        path: impl Into<PathBuf>,
        span: Option<Range<usize>>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            message: message.into(),
            location: Some(Location {
                path: path.into(),
                span,
            }),
            related: Vec::new(),
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(location) = &self.location {
            write!(f, "{}", location.path.display())?;
            if let Some(span) = &location.span {
                write!(f, ":{}..{}", span.start, span.end)?;
            }
            write!(f, ": ")?;
        }
        f.write_str(&self.message)
    }
}

impl std::error::Error for Diagnostic {}

/// An opaque handle, meaningful only in the arena that returned it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId(usize);

#[derive(Debug)]
pub struct Attribute {
    pub kind: AttributeKind,
    pub value: Value<'static>,
    pub location: Location,
}

#[derive(Debug)]
pub struct Child {
    pub role: AssociationKind,
    pub node: NodeId,
}

#[derive(Debug)]
pub struct Reference {
    pub role: AssociationKind,
    pub identifier: String,
    pub location: Location,
    pub resolved: Option<NodeId>,
}

#[derive(Debug)]
pub struct Payload {
    pub kind: PayloadKind,
    pub content: String,
    pub location: Location,
}

/// Arena records are immutable through the public API. Resource records carry
/// builder classes; the default (validated) record can only carry concrete kinds.
#[derive(Debug)]
pub struct Node<C = NodeKind> {
    class: C,
    location: Location,
    attributes: Vec<Attribute>,
    children: Vec<Child>,
    references: Vec<Reference>,
    payloads: Vec<Payload>,
    parent: Option<NodeId>,
}

impl<C> Node<C> {
    pub fn location(&self) -> &Location {
        &self.location
    }
    pub fn attribute(&self, kind: AttributeKind) -> Option<&Value<'static>> {
        self.attributes
            .iter()
            .find(|a| a.kind == kind)
            .map(|a| &a.value)
    }
    pub fn attributes(&self) -> &[Attribute] {
        &self.attributes
    }
    pub fn children(&self) -> &[Child] {
        &self.children
    }
    pub fn references(&self) -> &[Reference] {
        &self.references
    }
    pub fn payloads(&self) -> &[Payload] {
        &self.payloads
    }
    pub fn parent(&self) -> Option<NodeId> {
        self.parent
    }
    pub fn reference(&self, role: AssociationKind) -> Option<NodeId> {
        self.references
            .iter()
            .filter(|r| r.role == role)
            .find_map(|r| r.resolved)
    }
    pub fn string(&self, kind: AttributeKind) -> Option<&str> {
        self.attribute(kind)?.as_str()
    }
}

impl Node {
    pub fn kind(&self) -> NodeKind {
        self.class
    }
}

impl Node<NodeClass> {
    fn new(class: NodeClass, location: Location, parent: Option<NodeId>) -> Self {
        Self {
            class,
            location,
            parent,
            attributes: Vec::new(),
            children: Vec::new(),
            references: Vec::new(),
            payloads: Vec::new(),
        }
    }
}

/// An owned, unvalidated fragment. Only the builder can populate its arena.
pub struct ResourceStore {
    pub source: LoadedSource,
    pub authoring: crate::authoring::AuthoringResource,
    arena: Vec<Node<NodeClass>>,
    // Keyed by arena index and reference position. Untyped references need no entry.
    typed_references: BTreeMap<(usize, usize), ReqIfNonAbstractNodeKind>,
    discard: bool,
}

impl ResourceStore {
    /// An empty fragment, not a validated document.
    pub fn new(source: LoadedSource) -> Self {
        let arena = shells(Location {
            path: source.path().into(),
            span: None,
        });
        Self {
            source,
            arena,
            typed_references: BTreeMap::new(),
            authoring: Default::default(),
            discard: false,
        }
    }

    /// Appends declarations and modules in order.
    ///
    /// Supplied source origin and hierarchy settings replace the corresponding
    /// settings on this fragment. Omitted settings leave them unchanged.
    pub fn append_authoring(&mut self, mut authoring: crate::authoring::AuthoringResource) {
        self.authoring
            .declarations
            .append(&mut authoring.declarations);
        self.authoring.modules.append(&mut authoring.modules);
        if authoring.source.is_some() {
            self.authoring.source = authoring.source;
        }
        if authoring.source_hierarchy.is_some() {
            self.authoring.source_hierarchy = authoring.source_hierarchy;
        }
    }

    /// Reports whether a syntax adapter collected any authoring declarations.
    ///
    /// This does not inspect the event-built arena or resolve pending profiles.
    pub fn has_authoring_declarations(&self) -> bool {
        !self.authoring.declarations.is_empty()
    }

    /// Sets the fragment's origin for a generated source hierarchy.
    pub fn set_source_origin(&mut self, origin: crate::authoring::SourceResource) {
        self.authoring.source = Some(origin);
    }

    /// Requests a generated source hierarchy when these fragments are joined.
    ///
    /// Set this on one fragment per document.
    pub fn request_source_hierarchy(&mut self, hierarchy: crate::authoring::SourceHierarchy) {
        self.authoring.source_hierarchy = Some(hierarchy);
    }

    pub(crate) fn has_model_data(&self) -> bool {
        self.arena.len() > 2 || !self.arena[0].attributes.is_empty()
    }

    pub(crate) fn declarations(&self) -> impl Iterator<Item = (&str, NodeKind, &Location)> {
        self.arena.iter().filter_map(|node| {
            let kind = node.class.schema_kind();
            if kind != NodeKind::Header && !kind.is_a(NodeKind::Identifiable) {
                return None;
            }
            let attr = node
                .attributes
                .iter()
                .find(|a| a.kind == AttributeKind::Identifier)?;
            Some((attr.value.as_str()?, kind, &attr.location))
        })
    }

    pub(crate) fn has_header(&self) -> bool {
        self.arena.iter().any(|n| {
            n.class
                == NodeClass::Concrete(
                    ReqIfNonAbstractNodeKind::new(NodeKind::Header).expect("concrete kind"),
                )
        })
    }

    pub(crate) fn discard(&mut self) {
        self.discard = true;
    }

    pub(crate) fn is_discarded(&self) -> bool {
        self.discard
    }

    fn declaration(&self, identifier: &str) -> Option<(NodeId, &Node<NodeClass>)> {
        self.arena
            .iter()
            .enumerate()
            .find(|(_, node)| {
                let kind = node.class.schema_kind();
                (kind == NodeKind::Header || kind.is_a(NodeKind::Identifiable))
                    && node.string(AttributeKind::Identifier) == Some(identifier)
            })
            .map(|(index, node)| (NodeId(index), node))
    }

    pub(crate) fn validate_profile_values(
        &self,
        resources: &[ResourceStore],
    ) -> Result<(), Diagnostic> {
        let find = |id: &str| {
            resources.iter().enumerate().find_map(|(index, resource)| {
                resource
                    .declaration(id)
                    .map(|(node_id, node)| ((index, node_id), node))
            })
        };
        let mut errors = Vec::new();
        for node in &self.arena {
            for attr in &node.attributes {
                validate_scalar(attr, &mut errors);
            }
            for payload in &node.payloads {
                if payload.kind == PayloadKind::Xhtml {
                    normalize_xhtml(&payload.content)
                        .map_err(|message| diagnostic(&payload.location, message))?;
                }
            }
            if let Some(definition) = node
                .references
                .iter()
                .find(|r| r.role == AssociationKind::Definition)
                && let Some((_, definition)) = find(&definition.identifier)
                && let Some(datatype) = definition
                    .references
                    .iter()
                    .find(|r| r.role == AssociationKind::Type)
                && let Some((datatype_id, datatype)) = find(&datatype.identifier)
            {
                let kind = node.class.schema_kind();
                if kind == NodeKind::AttributeValueEnumeration {
                    let expected = kind
                        .association(AssociationKind::Values)
                        .expect("enumeration values have a literal association")
                        .target;
                    validate_enumeration_value(
                        node,
                        definition,
                        |selection| {
                            let Some(((resource, _), literal)) = find(&selection.identifier) else {
                                return Err(diagnostic(
                                    &selection.location,
                                    format!(
                                        "missing {expected:?} reference {:?}; external references are not supported",
                                        selection.identifier
                                    ),
                                ));
                            };
                            let actual = literal.class.schema_kind();
                            if !actual.is_a(expected) {
                                return Err(related(
                                    &selection.location,
                                    &literal.location,
                                    format!(
                                        "reference {:?} has wrong kind: expected {expected:?}, found {actual:?}",
                                        selection.identifier
                                    ),
                                ));
                            }
                            // Parent handles are local until join remaps the arenas.
                            let owner = literal.parent.map(|parent| (resource, parent));
                            Ok(Some((&literal.location, owner == Some(datatype_id))))
                        },
                        &mut errors,
                    );
                } else {
                    validate_value(node, datatype, &mut errors);
                }
            }
        }
        errors.into_iter().next().map_or(Ok(()), Err)
    }

    // Lowered sessions have empty shell attributes; legacy shell metadata stays intact.
    pub(crate) fn append_lowered(&mut self, other: ResourceStore) {
        let offset = self.arena.len();
        let remap = |id: NodeId| {
            if id.0 < 2 {
                id
            } else {
                NodeId(offset + id.0 - 2)
            }
        };
        for (index, mut node) in other.arena.into_iter().enumerate() {
            node.parent = node.parent.map(remap);
            for child in &mut node.children {
                child.node = remap(child.node);
            }
            for reference in &mut node.references {
                reference.resolved = reference.resolved.map(remap);
            }
            if index < 2 {
                debug_assert!(node.attributes.is_empty());
                self.arena[index].children.extend(
                    node.children
                        .into_iter()
                        .filter(|c| index != 0 || c.role != AssociationKind::Content),
                );
            } else {
                self.arena.push(node);
            }
        }
        self.typed_references.extend(
            other
                .typed_references
                .into_iter()
                .map(|((index, reference), kind)| ((remap(NodeId(index)).0, reference), kind)),
        );
    }
}

fn shells(location: Location) -> Vec<Node<NodeClass>> {
    let mut root = Node::new(
        NodeClass::Concrete(ReqIfNonAbstractNodeKind::new(NodeKind::Root).expect("concrete kind")),
        location.clone(),
        None,
    );
    root.children.push(Child {
        role: AssociationKind::Content,
        node: NodeId(1),
    });
    vec![
        root,
        Node::new(
            NodeClass::Concrete(
                ReqIfNonAbstractNodeKind::new(NodeKind::Content).expect("concrete kind"),
            ),
            location,
            Some(NodeId(0)),
        ),
    ]
}

/// Consumes borrowed events immediately, retaining owned scalars and provenance.
/// A failed emit permanently poisons the builder, even if its caller ignores it.
pub struct ResourceBuilder {
    resource: ResourceStore,
    stack: Vec<NodeId>,
    errors: Vec<Diagnostic>,
    session_language: Option<Location>,
    session_content: Option<Location>,
}

impl ResourceBuilder {
    /// Internal lowering may nest syntax owned by another resource. Validate the
    /// span against that original source, not the arena's owning resource.
    pub(crate) fn emit_from(
        &mut self,
        source: &LoadedSource,
        event: Event<'_>,
        span: Range<usize>,
    ) -> Result<(), Diagnostic> {
        self.emit_at(event, span, None, Some(source))
    }

    fn emit_at(
        &mut self,
        event: Event<'_>,
        span: Range<usize>,
        target_kind: Option<ReqIfNonAbstractNodeKind>,
        source: Option<&LoadedSource>,
    ) -> Result<(), Diagnostic> {
        if let Some(error) = self.errors.first() {
            return Err(error.clone());
        }
        let source = source.unwrap_or(&self.resource.source);
        let result = if source.buffer().get(span.clone()).is_none() {
            Err(Diagnostic::at(
                source.path(),
                None,
                format!("invalid source byte span {span:?}"),
            ))
        } else {
            self.apply(
                event,
                Location {
                    path: source.path().into(),
                    span: Some(span),
                },
                target_kind,
            )
        };
        if let Err(error) = &result {
            self.errors.insert(0, error.clone());
        }
        result
    }

    pub fn new(source: LoadedSource) -> Self {
        Self {
            resource: ResourceStore::new(source),
            stack: Vec::new(),
            errors: Vec::new(),
            session_language: None,
            session_content: None,
        }
    }

    pub fn finish(mut self) -> Result<ResourceStore, Vec<Diagnostic>> {
        if let Some(id) = self.stack.last() {
            self.errors.push(diagnostic(
                &self.resource.arena[id.0].location,
                "unbalanced events: node is not closed",
            ));
        }
        if self.errors.is_empty() {
            Ok(self.resource)
        } else {
            Err(self.errors)
        }
    }

    fn apply(
        &mut self,
        event: Event<'_>,
        location: Location,
        target_kind: Option<ReqIfNonAbstractNodeKind>,
    ) -> Result<(), Diagnostic> {
        let arena = &mut self.resource.arena;
        if let Event::BeginNode { class, role } = event {
            let parent = self.stack.last().copied();
            let id = match parent {
                None => {
                    if class
                        != NodeClass::Concrete(
                            ReqIfNonAbstractNodeKind::new(NodeKind::Root).expect("concrete kind"),
                        )
                        || role.is_some()
                    {
                        return Err(diagnostic(
                            &location,
                            "an event session must begin with Root and no role",
                        ));
                    }
                    self.session_language = None;
                    self.session_content = None;
                    NodeId(0)
                }
                Some(parent) => {
                    let role = role
                        .ok_or_else(|| diagnostic(&location, "contained node requires a role"))?;
                    let owner = &arena[parent.0];
                    let spec = owner.class.association(role).ok_or_else(|| {
                        diagnostic(
                            &location,
                            format!("unknown role {role:?} on {:?}", owner.class),
                        )
                    })?;
                    if !spec.association_type.is_composite()
                        || !accepts_child(owner.class, role, class)
                    {
                        return Err(diagnostic(
                            &location,
                            format!(
                                "wrong child class {class:?} for role {role:?} on {:?}",
                                owner.class
                            ),
                        ));
                    }
                    if class
                        == NodeClass::Concrete(
                            ReqIfNonAbstractNodeKind::new(NodeKind::Content)
                                .expect("concrete kind"),
                        )
                    {
                        check_single(
                            spec.cardinality,
                            self.session_content.as_ref(),
                            &location,
                            format!("role {role:?}"),
                        )?;
                        self.session_content = Some(location.clone());
                        NodeId(1)
                    } else {
                        // Header cardinality is document-wide, not fragment-wide.
                        if parent != NodeId(0) {
                            check_single(
                                spec.cardinality,
                                owner
                                    .children
                                    .iter()
                                    .filter(|c| c.role == role)
                                    .map(|c| &arena[c.node.0].location)
                                    .next(),
                                &location,
                                format!("role {role:?}"),
                            )?;
                        }
                        let id = NodeId(arena.len());
                        arena.push(Node::new(class, location.clone(), Some(parent)));
                        arena[parent.0].children.push(Child { role, node: id });
                        id
                    }
                }
            };
            if arena[id.0].location.span.is_none() {
                arena[id.0].location = location;
            }
            self.stack.push(id);
            return Ok(());
        }

        let id = self
            .stack
            .last()
            .copied()
            .ok_or_else(|| diagnostic(&location, "unbalanced events: no open node"))?;
        let node = &mut arena[id.0];
        match event {
            Event::Attribute { kind, value } => {
                let spec = node.class.attribute(kind).ok_or_else(|| {
                    diagnostic(
                        &location,
                        format!("unknown attribute {kind:?} on {:?}", node.class),
                    )
                })?;
                if spec.datatype != value.kind() {
                    return Err(diagnostic(
                        &location,
                        format!(
                            "attribute {kind:?} requires {:?}, found {:?}",
                            spec.datatype,
                            value.kind()
                        ),
                    ));
                }
                if id == NodeId(0) && kind == AttributeKind::Lang {
                    check_single(
                        spec.cardinality,
                        self.session_language.as_ref(),
                        &location,
                        format!("attribute {kind:?}"),
                    )?;
                    self.session_language = Some(location.clone());
                }
                if let Some(first) = node.attributes.iter().find(|a| a.kind == kind) {
                    if id == NodeId(0) && kind == AttributeKind::Lang {
                        if first.value != value {
                            return Err(related(
                                &location,
                                &first.location,
                                "conflicting document languages",
                            ));
                        }
                        return Ok(());
                    }
                    check_single(
                        spec.cardinality,
                        Some(&first.location),
                        &location,
                        format!("attribute {kind:?}"),
                    )?;
                }
                node.attributes.push(Attribute {
                    kind,
                    value: value.into_owned(),
                    location,
                });
            }
            Event::Reference { role, identifier } => {
                let spec = node.class.association(role).ok_or_else(|| {
                    diagnostic(
                        &location,
                        format!("unknown role {role:?} on {:?}", node.class),
                    )
                })?;
                if spec.association_type.is_composite() {
                    return Err(diagnostic(
                        &location,
                        format!("role {role:?} requires containment, not a reference"),
                    ));
                }
                check_single(
                    spec.cardinality,
                    node.references
                        .iter()
                        .find(|r| r.role == role)
                        .map(|r| &r.location),
                    &location,
                    format!("role {role:?}"),
                )?;
                if let Some(kind) = target_kind {
                    self.resource
                        .typed_references
                        .insert((id.0, node.references.len()), kind);
                }
                node.references.push(Reference {
                    role,
                    identifier: identifier.into(),
                    location,
                    resolved: None,
                });
            }
            Event::Payload { kind, content } => {
                if kind == PayloadKind::None || node.class.schema_kind().payload() != kind {
                    return Err(diagnostic(
                        &location,
                        format!("wrong payload kind {kind:?} on {:?}", node.class),
                    ));
                }
                if let Some(first) = node.payloads.first() {
                    return Err(related(&location, &first.location, "duplicate payload"));
                }
                node.payloads.push(Payload {
                    kind,
                    content: content.into(),
                    location,
                });
            }
            Event::EndNode => {
                if id != NodeId(0) {
                    // Unresolved classes still require their inherited shape now;
                    // family-specific requirements remain deferred until join.
                    let mut errors = validate_shape(node, node.class.schema_kind());
                    if node.class == NodeClass::UnresolvedAttributeDefinition
                        && !node
                            .references
                            .iter()
                            .any(|r| r.role == AssociationKind::Type)
                    {
                        errors.push(diagnostic(
                            &node.location,
                            "unresolved AttributeDefinition requires role Type",
                        ));
                    }
                    if let Some(first) = errors.first() {
                        self.errors.extend(errors.iter().skip(1).cloned());
                        return Err(first.clone());
                    }
                }
                self.stack.pop();
            }
            Event::BeginNode { .. } => unreachable!(),
        }
        Ok(())
    }
}

impl EventSink for ResourceBuilder {
    fn emit(&mut self, event: Event<'_>, span: Range<usize>) -> Result<(), Diagnostic> {
        self.emit_at(event, span, None, None)
    }

    fn emit_typed_reference(
        &mut self,
        role: AssociationKind,
        identifier: &str,
        target_kind: ReqIfNonAbstractNodeKind,
        span: Range<usize>,
    ) -> Result<(), Diagnostic> {
        self.emit_at(
            Event::Reference { role, identifier },
            span,
            Some(target_kind),
            None,
        )
    }
}

fn candidates(class: NodeClass) -> impl Iterator<Item = ReqIfNonAbstractNodeKind> {
    NodeKind::concrete().filter(move |kind| match class {
        NodeClass::Concrete(expected) => kind.kind() == expected.kind(),
        NodeClass::UnresolvedAttributeDefinition => kind.is_a(NodeKind::AttributeDefinition),
    })
}

fn accepts_child(owner: NodeClass, role: AssociationKind, child: NodeClass) -> bool {
    candidates(owner).any(|owner| candidates(child).any(|child| owner.kind().contains(role, child)))
}

fn check_single(
    cardinality: ReqIfCardinality,
    first: Option<&Location>,
    location: &Location,
    property: String,
) -> Result<(), Diagnostic> {
    if cardinality.max_occurs() == Some(1)
        && let Some(first) = first
    {
        return Err(related(
            location,
            first,
            format!("duplicate {property}; at most one is allowed"),
        ));
    }
    Ok(())
}

/// Shape validation uses inherited schema properties, including deferred classes
/// after inference. Target compatibility is checked separately against the arena.
fn validate_shape(node: &Node<NodeClass>, kind: NodeKind) -> Vec<Diagnostic> {
    let mut errors = Vec::new();
    for attr in &node.attributes {
        match node.class.attribute(attr.kind) {
            Some(spec) if spec.datatype == attr.value.kind() => {}
            _ => errors.push(diagnostic(
                &attr.location,
                format!(
                    "invalid attribute {:?} or scalar type on {kind:?}",
                    attr.kind
                ),
            )),
        }
    }
    for spec in kind.attributes() {
        let count = node
            .attributes
            .iter()
            .filter(|a| a.kind == spec.kind)
            .count();
        if count < spec.cardinality.min_occurs()
            || spec.cardinality.max_occurs().is_some_and(|max| count > max)
        {
            errors.push(diagnostic(
                &node.location,
                format!(
                    "attribute {:?} on {kind:?} requires {:?} cardinality, found {count}",
                    spec.kind, spec.cardinality
                ),
            ));
        }
    }
    for spec in kind.associations() {
        let count = node.children.iter().filter(|c| c.role == spec.role).count()
            + node
                .references
                .iter()
                .filter(|r| r.role == spec.role)
                .count();
        if count < spec.cardinality.min_occurs()
            || spec.cardinality.max_occurs().is_some_and(|max| count > max)
        {
            errors.push(diagnostic(
                &node.location,
                format!(
                    "role {:?} on {kind:?} requires {:?} cardinality, found {count}",
                    spec.role, spec.cardinality
                ),
            ));
        }
    }
    for payload in &node.payloads {
        if payload.kind == PayloadKind::None || payload.kind != kind.payload() {
            errors.push(diagnostic(
                &payload.location,
                format!("invalid payload on {kind:?}"),
            ));
        }
    }
    if kind == NodeKind::XhtmlContent && node.payloads.len() != 1 {
        errors.push(diagnostic(
            &node.location,
            "XhtmlContent requires exactly one XHTML payload",
        ));
    }
    errors
}

/// A validated document in the supported semantic profile. All returned nodes
/// have concrete schema kinds and all references resolve within this document.
pub struct Store {
    sources: Vec<LoadedSource>,
    arena: Vec<Node>,
    identifiers: BTreeMap<String, NodeId>,
}

impl Store {
    pub fn join(resources: Vec<ResourceStore>) -> Result<Self, Vec<Diagnostic>> {
        let resources = crate::authoring::resolve(resources)?;
        let mut errors = Vec::new();
        let mut sources = Vec::new();
        let mut typed_references = BTreeMap::new();
        let mut arena = shells(Location {
            path: resources
                .first()
                .map(|r| r.source.path().into())
                .unwrap_or_default(),
            span: None,
        });
        for resource in resources {
            let offset = arena.len();
            let remap = |id: NodeId| {
                if id.0 < 2 {
                    id
                } else {
                    NodeId(offset + id.0 - 2)
                }
            };
            for (index, mut node) in resource.arena.into_iter().enumerate() {
                node.parent = node.parent.map(remap);
                for child in &mut node.children {
                    child.node = remap(child.node);
                }
                for reference in &mut node.references {
                    reference.resolved = reference.resolved.map(remap);
                }
                if index < 2 {
                    let shell = &mut arena[index];
                    if shell.location.span.is_none() && node.location.span.is_some() {
                        shell.location = node.location;
                    }
                    for attr in node.attributes {
                        if let Some(first) = shell.attributes.iter().find(|a| a.kind == attr.kind) {
                            if first.value != attr.value {
                                errors.push(related(
                                    &attr.location,
                                    &first.location,
                                    "conflicting document languages",
                                ));
                            }
                        } else {
                            shell.attributes.push(attr);
                        }
                    }
                    shell.children.extend(
                        node.children
                            .into_iter()
                            .filter(|c| index != 0 || c.role != AssociationKind::Content),
                    );
                } else {
                    arena.push(node);
                }
            }
            typed_references.extend(
                resource
                    .typed_references
                    .into_iter()
                    .map(|((index, reference), kind)| ((remap(NodeId(index)).0, reference), kind)),
            );
            sources.push(resource.source);
        }

        for node in &mut arena {
            for payload in &mut node.payloads {
                if payload.kind == PayloadKind::Xhtml {
                    match normalize_xhtml(&payload.content) {
                        Ok(content) => payload.content = content,
                        Err(message) => errors.push(diagnostic(&payload.location, message)),
                    }
                }
            }
        }
        let mut identifiers: BTreeMap<String, NodeId> = BTreeMap::new();
        for (index, node) in arena.iter().enumerate() {
            if node.class.schema_kind() != NodeKind::Header
                && !node.class.schema_kind().is_a(NodeKind::Identifiable)
            {
                continue;
            }
            if let Some(attr) = node
                .attributes
                .iter()
                .find(|a| a.kind == AttributeKind::Identifier)
            {
                let Some(identifier) = attr.value.as_str() else {
                    continue;
                };
                if !is_ncname(identifier) {
                    errors.push(diagnostic(
                        &attr.location,
                        format!("identifier {identifier:?} is not a valid XML NCName"),
                    ));
                }
                if let Some(first) = identifiers.get(identifier) {
                    let first = arena[first.0]
                        .attributes
                        .iter()
                        .find(|a| a.kind == AttributeKind::Identifier)
                        .unwrap();
                    errors.push(related(
                        &attr.location,
                        &first.location,
                        format!("duplicate identifier {identifier:?}"),
                    ));
                } else {
                    identifiers.insert(identifier.into(), NodeId(index));
                }
            }
        }

        // Resolve every definition class before checking references to definitions.
        // The schema's Type association is the only datatype-to-definition map.
        for index in 2..arena.len() {
            if arena[index].class != NodeClass::UnresolvedAttributeDefinition {
                continue;
            }
            let node = &arena[index];
            let Some(reference) = node
                .references
                .iter()
                .find(|r| r.role == AssociationKind::Type)
            else {
                errors.push(diagnostic(
                    &node.location,
                    "unresolved AttributeDefinition requires role Type",
                ));
                continue;
            };
            let Some(target) = identifiers.get(&reference.identifier) else {
                errors.push(diagnostic(
                    &reference.location,
                    format!(
                        "missing datatype reference {:?} for AttributeDefinition",
                        reference.identifier
                    ),
                ));
                continue;
            };
            let target = &arena[target.0];
            let selected = crate::model::attribute_definition_kind(target.class.schema_kind());
            if let Some(kind) = selected {
                arena[index].class = NodeClass::Concrete(kind);
            } else {
                errors.push(related(&reference.location, &target.location, format!("reference {:?} has wrong kind: expected datatype for AttributeDefinition, found {:?}", reference.identifier, target.class)));
            }
        }

        let headers: Vec<_> = arena[0]
            .children
            .iter()
            .filter(|c| c.role == AssociationKind::Header)
            .map(|c| c.node)
            .collect();
        if headers.is_empty() {
            errors.push(Diagnostic {
                message: "document must contain exactly one header; none found".into(),
                location: None,
                related: Vec::new(),
            });
        }
        for header in headers.iter().skip(1) {
            errors.push(related(
                &arena[header.0].location,
                &arena[headers[0].0].location,
                "document must contain exactly one header; additional header found",
            ));
        }

        for index in 0..arena.len() {
            let node = &arena[index];
            let NodeClass::Concrete(kind) = node.class else {
                continue;
            };
            // Root counts are checked above; its content shell is canonical by construction.
            if kind.kind() != NodeKind::Root {
                errors.extend(validate_shape(node, kind.kind()));
            }
            if !supported(kind.kind()) {
                errors.push(diagnostic(
                    &node.location,
                    format!("unsupported semantic family {kind:?}"),
                ));
            }
            for attr in &node.attributes {
                validate_scalar(attr, &mut errors);
                if attr.kind == AttributeKind::ReqIfVersion
                    && attr.value.as_str() != Some(crate::model::REQIF_SPEC_VERSION)
                {
                    errors.push(diagnostic(
                        &attr.location,
                        format!(
                            "reqif_version must be the authored model version {}",
                            crate::model::REQIF_SPEC_VERSION
                        ),
                    ));
                }
                if attr.kind == AttributeKind::MaxLength
                    && matches!(attr.value, Value::Integer(value) if value < 0)
                {
                    errors.push(diagnostic(&attr.location, "max_length must be nonnegative"));
                }
                if attr.kind == AttributeKind::Accuracy
                    && matches!(attr.value, Value::Integer(value) if value < 0)
                {
                    errors.push(diagnostic(&attr.location, "accuracy must be nonnegative"));
                }
            }
            let reversed = match (
                node.attribute(AttributeKind::Min),
                node.attribute(AttributeKind::Max),
            ) {
                (Some(Value::Integer(min)), Some(Value::Integer(max))) => min > max,
                (Some(Value::Float(min)), Some(Value::Float(max))) => min > max,
                _ => false,
            };
            if reversed {
                errors.push(diagnostic(
                    &node.location,
                    "datatype min must not exceed max",
                ));
            }
            for child in &node.children {
                let target = &arena[child.node.0];
                if !accepts_child(node.class, child.role, target.class) {
                    errors.push(related(
                        &target.location,
                        &node.location,
                        format!(
                            "wrong child class {:?} for role {:?} on {kind:?}",
                            target.class, child.role
                        ),
                    ));
                }
            }
            for ref_index in 0..arena[index].references.len() {
                let reference = &arena[index].references[ref_index];
                let Some(spec) = kind
                    .association(reference.role)
                    .filter(|s| !s.association_type.is_composite())
                else {
                    errors.push(diagnostic(
                        &reference.location,
                        format!("invalid reference role {:?} on {kind:?}", reference.role),
                    ));
                    continue;
                };
                let Some(&target) = identifiers.get(&reference.identifier) else {
                    errors.push(diagnostic(
                        &reference.location,
                        format!(
                            "missing {:?} reference {:?}; external references are not supported",
                            spec.target, reference.identifier
                        ),
                    ));
                    continue;
                };
                let target_node = &arena[target.0];
                let NodeClass::Concrete(target_kind) = target_node.class else {
                    // Its failed inference already supplies the primary diagnostic.
                    continue;
                };
                let exact_kind = typed_references.get(&(index, ref_index)).copied();
                let wrong_kind = exact_kind
                    .filter(|&expected| expected != target_kind)
                    .map(ReqIfNonAbstractNodeKind::kind)
                    .or_else(|| (!target_kind.is_a(spec.target)).then_some(spec.target));
                if let Some(expected) = wrong_kind {
                    errors.push(related(
                        &reference.location,
                        &target_node.location,
                        format!(
                            "reference {:?} has wrong kind: expected {expected:?}, found {:?}",
                            reference.identifier,
                            target_kind.kind()
                        ),
                    ));
                } else {
                    arena[index].references[ref_index].resolved = Some(target);
                }
            }
        }

        for node in &arena {
            if node.class
                == NodeClass::Concrete(
                    ReqIfNonAbstractNodeKind::new(NodeKind::DatatypeDefinitionEnumeration)
                        .expect("concrete kind"),
                )
            {
                let mut keys = BTreeMap::new();
                for literal in node
                    .children
                    .iter()
                    .filter(|child| child.role == AssociationKind::SpecifiedValues)
                    .map(|child| &arena[child.node.0])
                {
                    let Some(properties) = literal
                        .children
                        .iter()
                        .find(|child| child.role == AssociationKind::Properties)
                        .map(|child| &arena[child.node.0])
                    else {
                        continue;
                    };
                    let Some(key) = properties
                        .attributes
                        .iter()
                        .find(|attribute| attribute.kind == AttributeKind::Key)
                    else {
                        continue;
                    };
                    let Value::Integer(key_value) = &key.value else {
                        continue;
                    };
                    if let Some(first) = keys.insert(*key_value, &key.location) {
                        errors.push(related(
                            &key.location,
                            first,
                            format!("duplicate enumeration key {key_value}"),
                        ));
                    }
                }
            }
            if node
                .class
                .schema_kind()
                .is_a(NodeKind::SpecElementWithAttributes)
            {
                let mut definitions: BTreeMap<&str, &Location> = BTreeMap::new();
                for child in node
                    .children
                    .iter()
                    .filter(|c| c.role == AssociationKind::Values)
                {
                    let value = &arena[child.node.0];
                    if let Some(reference) = value
                        .references
                        .iter()
                        .find(|r| r.role == AssociationKind::Definition)
                    {
                        if let Some(first) = definitions.get(reference.identifier.as_str()) {
                            errors.push(related(
                                &reference.location,
                                first,
                                format!(
                                    "duplicate value for definition {:?}",
                                    reference.identifier
                                ),
                            ));
                        } else {
                            definitions.insert(&reference.identifier, &reference.location);
                        }
                        if let Some(definition) = value.reference(AssociationKind::Definition)
                            && let Some(owner) = node.reference(AssociationKind::Type)
                            && arena[definition.0].parent != Some(owner)
                        {
                            errors.push(related(
                                &reference.location,
                                &arena[definition.0].location,
                                "definition does not belong to object's type",
                            ));
                        }
                    }
                }
            }
            if node.class.schema_kind().is_a(NodeKind::AttributeValue)
                && let Some(definition) = node.reference(AssociationKind::Definition)
            {
                if let Some(parent) = node.parent
                    && arena[parent.0]
                        .class
                        .schema_kind()
                        .is_a(NodeKind::AttributeDefinition)
                    && parent != definition
                {
                    errors.push(related(
                        &node.location,
                        &arena[definition.0].location,
                        "default value must reference its owning definition",
                    ));
                }
                if let Some(datatype) = arena[definition.0].reference(AssociationKind::Type) {
                    if node.class
                        == NodeClass::Concrete(
                            ReqIfNonAbstractNodeKind::new(NodeKind::AttributeValueEnumeration)
                                .expect("concrete kind"),
                        )
                    {
                        validate_enumeration_value(
                            node,
                            &arena[definition.0],
                            |selection| {
                                Ok(selection.resolved.map(|id| {
                                    let literal = &arena[id.0];
                                    (&literal.location, literal.parent == Some(datatype))
                                }))
                            },
                            &mut errors,
                        );
                    } else {
                        validate_value(node, &arena[datatype.0], &mut errors);
                    }
                }
            }
            if node.class
                == NodeClass::Concrete(
                    ReqIfNonAbstractNodeKind::new(NodeKind::SpecHierarchy).expect("concrete kind"),
                )
                && let Some(object) = node.reference(AssociationKind::Object)
                && let Some(owner) = arena[object.0].reference(AssociationKind::Type)
            {
                for reference in node
                    .references
                    .iter()
                    .filter(|r| r.role == AssociationKind::EditableAttributes)
                {
                    if let Some(definition) = reference.resolved
                        && arena[definition.0].parent != Some(owner)
                    {
                        errors.push(related(
                            &reference.location,
                            &arena[definition.0].location,
                            "editable attribute does not belong to hierarchy object's type",
                        ));
                    }
                }
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        let arena = arena
            .into_iter()
            .map(|node| {
                let NodeClass::Concrete(class) = node.class else {
                    unreachable!("unresolved classes were diagnosed")
                };
                Node {
                    class: class.kind(),
                    location: node.location,
                    attributes: node.attributes,
                    children: node.children,
                    references: node.references,
                    payloads: node.payloads,
                    parent: node.parent,
                }
            })
            .collect();
        Ok(Self {
            sources,
            arena,
            identifiers,
        })
    }

    pub fn sources(&self) -> &[LoadedSource] {
        &self.sources
    }
    pub fn root(&self) -> NodeId {
        NodeId(0)
    }
    pub fn content(&self) -> NodeId {
        NodeId(1)
    }
    pub fn node(&self, id: NodeId) -> Option<&Node> {
        self.arena.get(id.0)
    }
    pub fn find(&self, identifier: &str) -> Option<NodeId> {
        self.identifiers.get(identifier).copied()
    }
    pub fn nodes(&self) -> impl Iterator<Item = (NodeId, &Node)> {
        self.arena
            .iter()
            .enumerate()
            .map(|(index, node)| (NodeId(index), node))
    }
    pub fn of_kind(&self, kind: NodeKind) -> impl Iterator<Item = (NodeId, &Node)> {
        self.nodes().filter(move |(_, node)| node.kind() == kind)
    }
}

// Structural support does not imply complete semantic validation for a family.
fn supported(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Root
            | NodeKind::Content
            | NodeKind::Header
            | NodeKind::AlternativeId
            | NodeKind::DatatypeDefinitionString
            | NodeKind::DatatypeDefinitionXhtml
            | NodeKind::AttributeDefinitionXhtml
            | NodeKind::AttributeValueXhtml
            | NodeKind::XhtmlContent
            | NodeKind::SpecObjectType
            | NodeKind::AttributeDefinitionString
            | NodeKind::SpecObject
            | NodeKind::AttributeValueString
            | NodeKind::DatatypeDefinitionBoolean
            | NodeKind::DatatypeDefinitionInteger
            | NodeKind::DatatypeDefinitionReal
            | NodeKind::DatatypeDefinitionDate
            | NodeKind::DatatypeDefinitionEnumeration
            | NodeKind::EnumValue
            | NodeKind::EmbeddedValue
            | NodeKind::AttributeDefinitionBoolean
            | NodeKind::AttributeDefinitionInteger
            | NodeKind::AttributeDefinitionReal
            | NodeKind::AttributeDefinitionDate
            | NodeKind::AttributeDefinitionEnumeration
            | NodeKind::AttributeValueBoolean
            | NodeKind::AttributeValueInteger
            | NodeKind::AttributeValueReal
            | NodeKind::AttributeValueDate
            | NodeKind::AttributeValueEnumeration
            | NodeKind::SpecificationType
            | NodeKind::Specification
            | NodeKind::SpecHierarchy
            | NodeKind::SpecRelationType
            | NodeKind::SpecRelation
            | NodeKind::RelationGroupType
    )
}

/// Normalize an authored XML fragment to one standalone XHTML div or p.
/// Unqualified fragments inherit the XHTML namespace from an enclosing div.
/// This checks a conservative vocabulary, not the full XHTML content model or safety.
pub fn normalize_xhtml(fragment: &str) -> Result<String, String> {
    if fragment
        .trim_start_matches('\u{feff}')
        .trim_start()
        .starts_with("<?xml")
    {
        return Err("XHTML fragments must not contain an XML declaration".into());
    }
    if let Ok(doc) = roxmltree::Document::parse(fragment) {
        let root = doc.root_element();
        if root.tag_name().namespace() == Some("http://www.w3.org/1999/xhtml")
            && matches!(root.tag_name().name(), "div" | "p")
            // Document parsing omits outside-root whitespace, which is meaningful
            // when the same input is an authored fragment.
            && root.range() == (0..fragment.len())
        {
            return serialize_xhtml(root);
        }
    }
    let wrapped = format!("<div xmlns=\"http://www.w3.org/1999/xhtml\">{fragment}</div>");
    let doc =
        roxmltree::Document::parse(&wrapped).map_err(|e| format!("invalid XHTML fragment: {e}"))?;
    serialize_xhtml(doc.root_element())
}

/// Validate and serialize a parsed XHTML block with standalone namespace bindings.
/// XML adapters can pass a subtree whose prefixes were declared on ReqIF ancestors.
/// Only div/p roots, basic XHTML elements, and unqualified or xml attributes are supported.
pub fn serialize_xhtml(root: roxmltree::Node<'_, '_>) -> Result<String, String> {
    const XHTML: &str = "http://www.w3.org/1999/xhtml";
    const XML: &str = "http://www.w3.org/XML/1998/namespace";
    fn escaped(text: &str) -> Result<String, String> {
        if !text.chars().all(|c| matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')) {
            return Err("invalid XML 1.0 character in XHTML".into());
        }
        Ok(text
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\t', "&#9;")
            .replace('\n', "&#10;")
            .replace('\r', "&#13;"))
    }
    if !root.is_element() || !matches!(root.tag_name().name(), "div" | "p") {
        return Err("XHTML requires a single div or p block".into());
    }
    let mut out = String::new();
    let mut pending = vec![(root, true)];
    while let Some(edge) = pending.pop() {
        match edge {
            (node, true) if node.is_element() => {
                pending.push((node, false));
                let mut child = node.last_child();
                while let Some(next) = child {
                    pending.push((next, true));
                    child = next.prev_sibling();
                }
                let tag = node.tag_name();
                if tag.namespace() != Some(XHTML)
                    || !matches!(
                        tag.name(),
                        "div"
                            | "p"
                            | "br"
                            | "b"
                            | "i"
                            | "em"
                            | "strong"
                            | "span"
                            | "a"
                            | "ul"
                            | "ol"
                            | "li"
                            | "dl"
                            | "dt"
                            | "dd"
                            | "table"
                            | "caption"
                            | "thead"
                            | "tbody"
                            | "tfoot"
                            | "tr"
                            | "th"
                            | "td"
                            | "col"
                            | "colgroup"
                            | "h1"
                            | "h2"
                            | "h3"
                            | "h4"
                            | "h5"
                            | "h6"
                            | "pre"
                            | "code"
                            | "blockquote"
                            | "address"
                            | "hr"
                            | "sub"
                            | "sup"
                            | "img"
                    )
                {
                    return Err(format!("unsupported XHTML element {:?}", tag));
                }
                out.push('<');
                out.push_str(tag.name());
                if node == root {
                    out.push_str(" xmlns=\"http://www.w3.org/1999/xhtml\"");
                }
                for attr in node.attributes() {
                    out.push(' ');
                    match attr.namespace() {
                        None => {}
                        Some(XML) => out.push_str("xml:"),
                        _ => return Err("unsupported XHTML attribute namespace".into()),
                    }
                    out.push_str(attr.name());
                    out.push_str("=\"");
                    out.push_str(&escaped(attr.value())?);
                    out.push('"');
                }
                out.push('>');
            }
            (node, false) if node.is_element() => {
                out.push_str("</");
                out.push_str(node.tag_name().name());
                out.push('>');
            }
            (node, true) if node.is_text() => out.push_str(&escaped(node.text().unwrap_or(""))?),
            (node, true) if node.is_comment() => {
                let text = node.text().unwrap_or("");
                escaped(text)?;
                out.push_str("<!--");
                out.push_str(text);
                out.push_str("-->");
            }
            (_, true) => return Err("unsupported XHTML processing instruction".into()),
            _ => {}
        }
    }
    Ok(out)
}

fn diagnostic(location: &Location, message: impl Into<String>) -> Diagnostic {
    Diagnostic::at(location.path.clone(), location.span.clone(), message)
}

fn related(location: &Location, first: &Location, message: impl Into<String>) -> Diagnostic {
    let mut error = diagnostic(location, message);
    error.related.push(first.clone());
    error
}

fn validate_date(value: &str, field: &str, location: &Location, errors: &mut Vec<Diagnostic>) {
    if OffsetDateTime::parse(value, &Rfc3339).is_err() {
        errors.push(diagnostic(
            location,
            format!("{field} must be a valid explicit RFC3339 timestamp, found {value:?}"),
        ));
    }
}

fn validate_scalar(attr: &Attribute, errors: &mut Vec<Diagnostic>) {
    if let Value::DateTime(value) = &attr.value {
        validate_date(value, &format!("{:?}", attr.kind), &attr.location, errors);
    }
    if let Value::Float(value) = attr.value
        && !value.is_finite()
    {
        errors.push(diagnostic(&attr.location, "real numbers must be finite"));
    }
}

fn validate_value<C>(node: &Node<C>, datatype: &Node<C>, errors: &mut Vec<Diagnostic>) {
    let Some(value) = node
        .attributes
        .iter()
        .find(|a| a.kind == AttributeKind::TheValue)
    else {
        return;
    };
    if let Some(Value::Integer(max)) = datatype.attribute(AttributeKind::MaxLength)
        && let Some(text) = value.value.as_str()
        && *max >= 0
        && text.chars().count() as u128 > *max as u128
    {
        errors.push(related(
            &value.location,
            &datatype.location,
            format!(
                "string length {} exceeds max_length {max}",
                text.chars().count()
            ),
        ));
    }
    let outside = match (
        &value.value,
        datatype.attribute(AttributeKind::Min),
        datatype.attribute(AttributeKind::Max),
    ) {
        (Value::Integer(n), Some(Value::Integer(min)), Some(Value::Integer(max))) => {
            n < min || n > max
        }
        (Value::Float(n), Some(Value::Float(min)), Some(Value::Float(max))) => n < min || n > max,
        _ => false,
    };
    if outside {
        errors.push(related(
            &value.location,
            &datatype.location,
            "value is outside datatype bounds",
        ));
    }
}

// Joined values already reported unresolved or wrong-kind references. Their
// lookup returns Ok(None) for those selections to avoid repeating diagnostics.
fn validate_enumeration_value<'a>(
    node: &Node<NodeClass>,
    definition: &Node<NodeClass>,
    resolve: impl Fn(&Reference) -> Result<Option<(&'a Location, bool)>, Diagnostic>,
    errors: &mut Vec<Diagnostic>,
) {
    let selections: Vec<_> = node
        .references
        .iter()
        .filter(|reference| reference.role == AssociationKind::Values)
        .collect();
    if definition.attribute(AttributeKind::MultiValued) == Some(&Value::Boolean(false))
        && selections.len() > 1
    {
        errors.push(related(
            &selections[1].location,
            &definition.location,
            "single-valued enumeration selects more than one value",
        ));
    }

    let mut selected = BTreeMap::new();
    for selection in selections {
        if let Some(first) = selected.insert(selection.identifier.as_str(), &selection.location) {
            errors.push(related(
                &selection.location,
                first,
                format!("duplicate enumeration value {:?}", selection.identifier),
            ));
        }
        match resolve(selection) {
            Ok(Some((literal, false))) => errors.push(related(
                &selection.location,
                literal,
                format!(
                    "enumeration value {:?} does not belong to the definition's datatype",
                    selection.identifier
                ),
            )),
            Ok(_) => {}
            Err(error) => errors.push(error),
        }
    }
}

pub(crate) fn is_ncname(value: &str) -> bool {
    let mut chars = value.chars();
    chars.next().is_some_and(is_name_start)
        && chars.all(|c| {
            is_name_start(c)
                || matches!(c, '-' | '.' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}')
        })
}

// XML 1.0 (Fifth Edition), NameStartChar with ':' excluded for NCName.
fn is_name_start(c: char) -> bool {
    matches!(c,
        'A'..='Z' | '_' | 'a'..='z' | '\u{C0}'..='\u{D6}' | '\u{D8}'..='\u{F6}'
        | '\u{F8}'..='\u{2FF}' | '\u{370}'..='\u{37D}' | '\u{37F}'..='\u{1FFF}'
        | '\u{200C}'..='\u{200D}' | '\u{2070}'..='\u{218F}' | '\u{2C00}'..='\u{2FEF}'
        | '\u{3001}'..='\u{D7FF}' | '\u{F900}'..='\u{FDCF}' | '\u{FDF0}'..='\u{FFFD}'
        | '\u{10000}'..='\u{EFFFF}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use AttributeKind as A;

    const DATE: &str = "2026-07-31T12:00:00Z";

    fn emit(builder: &mut ResourceBuilder, event: Event<'_>) {
        builder.emit(event, 0..1).unwrap();
    }

    fn begin(builder: &mut ResourceBuilder, kind: NodeKind, role: Option<AssociationKind>) {
        emit(
            builder,
            Event::BeginNode {
                class: NodeClass::Concrete(
                    ReqIfNonAbstractNodeKind::new(kind).expect("concrete kind"),
                ),
                role,
            },
        );
    }

    fn end(builder: &mut ResourceBuilder) {
        emit(builder, Event::EndNode);
    }

    fn attr(builder: &mut ResourceBuilder, kind: A, value: Value<'_>) {
        emit(builder, Event::Attribute { kind, value });
    }

    fn string(builder: &mut ResourceBuilder, kind: A, value: &str) {
        attr(builder, kind, Value::String(value.into()));
    }

    fn reference(builder: &mut ResourceBuilder, role: AssociationKind, identifier: &str) {
        emit(builder, Event::Reference { role, identifier });
    }

    fn metadata(builder: &mut ResourceBuilder, identifier: &str) {
        string(builder, A::Identifier, identifier);
        attr(builder, A::LastChange, Value::DateTime(DATE.into()));
    }

    fn builder(path: &str) -> ResourceBuilder {
        let mut builder =
            ResourceBuilder::new(LoadedSource::new(path.into(), "source text\n".into()));
        begin(&mut builder, NodeKind::Root, None);
        builder
    }

    fn finish(mut builder: ResourceBuilder) -> ResourceStore {
        end(&mut builder);
        builder.finish().unwrap()
    }

    fn header(builder: &mut ResourceBuilder, identifier: &str, date: &str, version: &str) {
        begin(builder, NodeKind::Header, Some(AssociationKind::Header));
        string(builder, A::Identifier, identifier);
        attr(builder, A::CreationTime, Value::DateTime(date.into()));
        for (kind, value) in [
            (A::ReqIfToolId, "core"),
            (A::ReqIfVersion, version),
            (A::SourceToolId, "test"),
            (A::Title, "Test document"),
        ] {
            string(builder, kind, value);
        }
        end(builder);
    }

    fn document(max: i64) -> ResourceStore {
        let mut b = builder("document");
        header(&mut b, "DOC", DATE, "1.2");
        begin(&mut b, NodeKind::Content, Some(AssociationKind::Content));
        begin(
            &mut b,
            NodeKind::DatatypeDefinitionString,
            Some(AssociationKind::Datatypes),
        );
        metadata(&mut b, "DT");
        attr(&mut b, A::MaxLength, Value::Integer(max));
        end(&mut b);
        end(&mut b);
        finish(b)
    }

    fn types(datatype: &str, extra_attribute: bool) -> ResourceStore {
        let mut b = builder("types");
        begin(&mut b, NodeKind::Content, Some(AssociationKind::Content));
        begin(
            &mut b,
            NodeKind::SpecObjectType,
            Some(AssociationKind::SpecTypes),
        );
        metadata(&mut b, "TYPE");
        string(&mut b, A::LongName, "Inherited name");
        emit(
            &mut b,
            Event::BeginNode {
                class: NodeClass::UnresolvedAttributeDefinition,
                role: Some(AssociationKind::SpecAttributes),
            },
        );
        metadata(&mut b, "ATTR");
        attr(&mut b, A::IsEditable, Value::Boolean(true));
        if extra_attribute {
            attr(&mut b, A::MultiValued, Value::Boolean(false));
        }
        reference(&mut b, AssociationKind::Type, datatype);
        end(&mut b);
        end(&mut b);
        begin(
            &mut b,
            NodeKind::SpecObjectType,
            Some(AssociationKind::SpecTypes),
        );
        metadata(&mut b, "OTHER");
        end(&mut b);
        end(&mut b);
        finish(b)
    }

    fn objects(
        identifier: &str,
        type_id: &str,
        definition: &str,
        values: &[&str],
    ) -> ResourceStore {
        let mut b = builder("objects");
        begin(&mut b, NodeKind::Content, Some(AssociationKind::Content));
        begin(
            &mut b,
            NodeKind::SpecObject,
            Some(AssociationKind::SpecObjects),
        );
        metadata(&mut b, identifier);
        reference(&mut b, AssociationKind::Type, type_id);
        for (index, value) in values.iter().enumerate() {
            begin(
                &mut b,
                NodeKind::AttributeValueString,
                Some(AssociationKind::Values),
            );
            b.emit(
                Event::Reference {
                    role: AssociationKind::Definition,
                    identifier: definition,
                },
                index..index + 1,
            )
            .unwrap();
            string(&mut b, A::TheValue, value);
            end(&mut b);
        }
        end(&mut b);
        end(&mut b);
        finish(b)
    }

    fn fragments() -> Vec<ResourceStore> {
        vec![
            objects("REQ", "TYPE", "ATTR", &["\u{e9}\u{1f600}"]),
            types("DT", false),
            document(2),
        ]
    }

    fn errors(resources: Vec<ResourceStore>) -> Vec<Diagnostic> {
        match Store::join(resources) {
            Ok(_) => panic!("expected invalid document"),
            Err(errors) => errors,
        }
    }

    #[test]
    fn offset_sink_preserves_typed_reference_and_shifts_its_location() {
        let mut b = builder("objects");
        begin(&mut b, NodeKind::Content, Some(AssociationKind::Content));
        begin(
            &mut b,
            NodeKind::SpecObject,
            Some(AssociationKind::SpecObjects),
        );
        metadata(&mut b, "REQ");
        crate::events::OffsetSink {
            sink: &mut b,
            offset: 4,
        }
        .emit_typed_reference(
            AssociationKind::Type,
            "TYPE",
            ReqIfNonAbstractNodeKind::new(NodeKind::SpecRelationType).unwrap(),
            2..6,
        )
        .unwrap();
        end(&mut b);
        end(&mut b);

        let errors = errors(vec![document(2), types("DT", false), finish(b)]);
        assert_eq!(
            errors,
            vec![related(
                &Location {
                    path: "objects".into(),
                    span: Some(6..10),
                },
                &Location {
                    path: "types".into(),
                    span: Some(0..1),
                },
                "reference \"TYPE\" has wrong kind: expected SpecRelationType, found SpecObjectType",
            )]
        );
    }

    #[test]
    fn failed_typed_reference_poisons_builder() {
        let mut b = builder("objects");
        let error = b
            .emit_typed_reference(
                AssociationKind::Type,
                "TYPE",
                ReqIfNonAbstractNodeKind::new(NodeKind::SpecObjectType).unwrap(),
                3..7,
            )
            .unwrap_err();
        assert!(error.message.contains("unknown role Type"));
        assert_eq!(b.emit(Event::EndNode, 0..1), Err(error.clone()));
        assert_eq!(b.finish().err().unwrap().first(), Some(&error));
    }

    #[test]
    fn xhtml_normalization_is_stable_and_payload_is_required() {
        for text in [
            "",
            "plain &amp; text",
            "<p>one</p><p>two</p>",
            "<p xmlns='http://www.w3.org/1999/xhtml' xml:lang='en'>a<!--note--><br/>b</p>",
        ] {
            let first = normalize_xhtml(text).unwrap();
            assert_eq!(normalize_xhtml(&first).unwrap(), first);
        }
        let mut b = builder("missing-payload");
        begin(&mut b, NodeKind::Content, Some(AssociationKind::Content));
        begin(
            &mut b,
            NodeKind::SpecObject,
            Some(AssociationKind::SpecObjects),
        );
        begin(
            &mut b,
            NodeKind::AttributeValueXhtml,
            Some(AssociationKind::Values),
        );
        begin(
            &mut b,
            NodeKind::XhtmlContent,
            Some(AssociationKind::TheValue),
        );
        assert!(
            b.emit(Event::EndNode, 0..1)
                .unwrap_err()
                .message
                .contains("exactly one XHTML payload")
        );
        assert!(b.finish().is_err());

        let mut b = builder("duplicate-payload");
        begin(&mut b, NodeKind::Content, Some(AssociationKind::Content));
        begin(
            &mut b,
            NodeKind::SpecObject,
            Some(AssociationKind::SpecObjects),
        );
        begin(
            &mut b,
            NodeKind::AttributeValueXhtml,
            Some(AssociationKind::Values),
        );
        begin(
            &mut b,
            NodeKind::XhtmlContent,
            Some(AssociationKind::TheValue),
        );
        for index in 0..2 {
            let result = b.emit(
                Event::Payload {
                    kind: PayloadKind::Xhtml,
                    content: "<p>text</p>",
                },
                0..1,
            );
            if index == 0 {
                result.unwrap();
            } else {
                assert!(result.unwrap_err().message.contains("duplicate payload"));
            }
        }
        assert!(b.finish().is_err());
    }

    #[test]
    fn xhtml_fragment_whitespace_is_not_document_whitespace() {
        let fragment = " \n<div xmlns='http://www.w3.org/1999/xhtml'> a <em>b</em> c </div>\t ";
        let normalized = normalize_xhtml(fragment).unwrap();
        let doc = roxmltree::Document::parse(&normalized).unwrap();
        let root = doc.root_element();
        assert_eq!(root.first_child().unwrap().text(), Some(" \n"));
        assert_eq!(root.last_child().unwrap().text(), Some("\t "));
        assert_eq!(normalize_xhtml(&normalized).unwrap(), normalized);
    }

    #[test]
    fn cross_resource_inference_remaps_nested_nodes_and_preserves_source_order() {
        let store = Store::join(fragments()).unwrap();
        assert_eq!(store.nodes().count(), 9);
        assert_eq!(
            store
                .sources()
                .iter()
                .map(|s| s.path().to_str().unwrap())
                .collect::<Vec<_>>(),
            ["objects", "types", "document"]
        );
        let object_id = store.find("REQ").unwrap();
        let object = store.node(object_id).unwrap();
        let type_id = object.reference(AssociationKind::Type).unwrap();
        let object_type = store.node(type_id).unwrap();
        let definition_id = store.find("ATTR").unwrap();
        let definition = store.node(definition_id).unwrap();
        let value = store.node(object.children()[0].node).unwrap();
        assert_eq!(object_type.children()[0].node, definition_id);
        assert_eq!(definition.parent(), Some(type_id));
        assert_eq!(value.parent(), Some(object_id));
        assert_eq!(
            value.reference(AssociationKind::Definition),
            Some(definition_id)
        );
        assert_eq!(definition.kind(), NodeKind::AttributeDefinitionString);
        assert_eq!(
            definition.reference(AssociationKind::Type),
            store.find("DT")
        );
        assert_eq!(definition.location().path, PathBuf::from("types"));
        assert_eq!(definition.location().span, Some(0..1));
        assert_eq!(object_type.string(A::LongName), Some("Inherited name"));
        assert_eq!(value.string(A::TheValue).unwrap().chars().count(), 2);
        assert_eq!(store.of_kind(NodeKind::AttributeDefinition).count(), 0);
        assert_eq!(store.of_kind(NodeKind::Root).count(), 1);
        assert_eq!(store.of_kind(NodeKind::Content).count(), 1);
        assert_eq!(object.parent(), Some(store.content()));
        assert!(store.find("missing").is_none());
        assert!(store.node(NodeId(usize::MAX)).is_none());
        let children = store.node(store.root()).unwrap().children();
        assert_eq!(
            children
                .iter()
                .find(|c| c.role == AssociationKind::Header)
                .unwrap()
                .node,
            store.find("DOC").unwrap()
        );
    }

    #[test]
    fn wrong_class_role_and_scalar_events_poison_builder() {
        for event in [
            Event::BeginNode {
                class: NodeClass::Concrete(
                    ReqIfNonAbstractNodeKind::new(NodeKind::SpecObject).expect("concrete kind"),
                ),
                role: Some(AssociationKind::Header),
            },
            Event::BeginNode {
                class: NodeClass::Concrete(
                    ReqIfNonAbstractNodeKind::new(NodeKind::Header).expect("concrete kind"),
                ),
                role: Some(AssociationKind::Source),
            },
            Event::Attribute {
                kind: A::Lang,
                value: Value::Boolean(true),
            },
            Event::Attribute {
                kind: A::Identifier,
                value: Value::String("ID".into()),
            },
            Event::Reference {
                role: AssociationKind::Header,
                identifier: "DOC",
            },
            Event::Payload {
                kind: PayloadKind::ForeignXml,
                content: "<x/>",
            },
        ] {
            let mut b = builder("bad");
            assert!(b.emit(event, 0..1).is_err());
            assert!(b.emit(Event::EndNode, 0..1).is_err());
            assert!(b.finish().is_err());
        }
    }

    #[test]
    fn required_inherited_attributes_and_associations_are_checked_at_end() {
        let mut b = builder("missing");
        begin(&mut b, NodeKind::Content, Some(AssociationKind::Content));
        begin(
            &mut b,
            NodeKind::SpecObject,
            Some(AssociationKind::SpecObjects),
        );
        assert!(b.emit(Event::EndNode, 0..1).is_err());
        let errors = b.finish().err().unwrap();
        for property in ["Identifier", "LastChange", "Type"] {
            assert!(
                errors.iter().any(|e| e.message.contains(property)),
                "{errors:?}"
            );
        }
        let mut b = builder("header");
        begin(&mut b, NodeKind::Header, Some(AssociationKind::Header));
        assert!(b.emit(Event::EndNode, 0..1).is_err());
        assert!(b.finish().is_err());
    }

    #[test]
    fn single_attributes_references_and_children_report_both_locations() {
        for mode in 0..3 {
            let mut b = builder("single");
            begin(&mut b, NodeKind::Content, Some(AssociationKind::Content));
            begin(
                &mut b,
                NodeKind::SpecObject,
                Some(AssociationKind::SpecObjects),
            );
            metadata(&mut b, "REQ");
            reference(&mut b, AssociationKind::Type, "TYPE");
            let event = match mode {
                0 => Event::Attribute {
                    kind: A::Identifier,
                    value: Value::String("NEXT".into()),
                },
                1 => Event::Reference {
                    role: AssociationKind::Type,
                    identifier: "OTHER",
                },
                _ => {
                    begin(
                        &mut b,
                        NodeKind::AlternativeId,
                        Some(AssociationKind::AlternativeId),
                    );
                    string(&mut b, A::Identifier, "external:anything");
                    end(&mut b);
                    Event::BeginNode {
                        class: NodeClass::Concrete(
                            ReqIfNonAbstractNodeKind::new(NodeKind::AlternativeId)
                                .expect("concrete kind"),
                        ),
                        role: Some(AssociationKind::AlternativeId),
                    }
                }
            };
            let error = b.emit(event, 2..5).unwrap_err();
            assert_eq!(error.location.unwrap().span, Some(2..5));
            assert_eq!(error.related[0].span, Some(0..1));
            assert!(b.finish().is_err());
        }
    }

    #[test]
    fn unbalanced_sessions_and_invalid_utf8_spans_never_return_partial_success() {
        assert!(builder("open").finish().is_err());
        let mut b = builder("closed");
        end(&mut b);
        assert!(b.emit(Event::EndNode, 0..0).is_err());
        assert!(b.finish().is_err());
        for span in [0..100, Range { start: 4, end: 2 }, 1..2] {
            let mut b =
                ResourceBuilder::new(LoadedSource::new("unicode".into(), "\u{e9}abc".into()));
            let error = b
                .emit(
                    Event::BeginNode {
                        class: NodeClass::Concrete(
                            ReqIfNonAbstractNodeKind::new(NodeKind::Root).expect("concrete kind"),
                        ),
                        role: None,
                    },
                    span,
                )
                .unwrap_err();
            assert!(error.message.contains("invalid source byte span"));
            assert_eq!(error.location.unwrap().span, None);
            assert!(b.finish().is_err());
        }
    }

    #[test]
    fn duplicate_content_in_a_root_session_poisons_the_builder() {
        let mut builder = builder("duplicate-content");
        let content = Event::BeginNode {
            class: NodeClass::Concrete(
                ReqIfNonAbstractNodeKind::new(NodeKind::Content).expect("Content is concrete"),
            ),
            role: Some(AssociationKind::Content),
        };
        builder.emit(content.clone(), 1..2).unwrap();
        end(&mut builder);

        let error = builder.emit(content, 3..4).unwrap_err();
        assert!(error.message.contains("duplicate role Content"), "{error}");
        assert_eq!(
            error
                .location
                .as_ref()
                .and_then(|location| location.span.clone()),
            Some(3..4)
        );
        assert_eq!(error.related[0].span, Some(1..2));
        assert_eq!(builder.finish().err().unwrap().first(), Some(&error));
    }

    #[test]
    fn repeated_shell_sessions_merge_without_merging_entities() {
        let mut b = builder("sessions");
        string(&mut b, A::Lang, "en");
        header(&mut b, "DOC", DATE, "1.2");
        end(&mut b);
        for id in ["TYPE1", "TYPE2"] {
            begin(&mut b, NodeKind::Root, None);
            string(&mut b, A::Lang, "en");
            begin(&mut b, NodeKind::Content, Some(AssociationKind::Content));
            begin(
                &mut b,
                NodeKind::SpecObjectType,
                Some(AssociationKind::SpecTypes),
            );
            metadata(&mut b, id);
            end(&mut b);
            end(&mut b);
            end(&mut b);
        }
        let store = Store::join(vec![b.finish().unwrap()]).unwrap();
        assert_eq!(store.nodes().count(), 5);
        assert_eq!(
            store.node(store.root()).unwrap().string(A::Lang),
            Some("en")
        );
        assert_eq!(store.node(store.content()).unwrap().children().len(), 2);
    }

    #[test]
    fn conflicting_languages_report_both_event_locations_within_and_across_resources() {
        let mut b = builder("sessions");
        string(&mut b, A::Lang, "en");
        end(&mut b);
        begin(&mut b, NodeKind::Root, None);
        let error = b
            .emit(
                Event::Attribute {
                    kind: A::Lang,
                    value: Value::String("de".into()),
                },
                2..4,
            )
            .unwrap_err();
        assert!(error.message.contains("conflicting document languages"));
        assert_eq!(error.related[0].span, Some(0..1));
        assert!(b.finish().is_err());

        let languages = |second| {
            let mut a = builder("first");
            string(&mut a, A::Lang, "en");
            let mut b = builder("second");
            string(&mut b, A::Lang, second);
            vec![finish(a), finish(b), document(2)]
        };
        assert!(Store::join(languages("en")).is_ok());
        let errors = errors(languages("de"));
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].related[0].path, PathBuf::from("first"));
    }

    #[test]
    fn header_cardinality_is_only_document_wide_and_missing_has_no_fake_path() {
        for resources in [
            Vec::new(),
            vec![ResourceStore::new(LoadedSource::new(
                "empty".into(),
                "".into(),
            ))],
            vec![types("missing", false)],
        ] {
            let errors = errors(resources);
            let missing = errors
                .iter()
                .find(|e| e.message.contains("none found"))
                .unwrap();
            assert_eq!(missing.location, None);
        }
        let mut b = builder("headers");
        header(&mut b, "DOC1", DATE, "1.2");
        header(&mut b, "DOC2", DATE, "1.2");
        let errors = errors(vec![finish(b)]);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("additional header"));
        assert_eq!(errors[0].related.len(), 1);
    }

    #[test]
    fn duplicates_share_namespace_and_preserve_first_provenance() {
        let mut b = builder("duplicate");
        begin(&mut b, NodeKind::Header, Some(AssociationKind::Header));
        b.emit(
            Event::Attribute {
                kind: A::Identifier,
                value: Value::String("ATTR".into()),
            },
            2..5,
        )
        .unwrap();
        attr(&mut b, A::CreationTime, Value::DateTime(DATE.into()));
        for kind in [A::ReqIfToolId, A::SourceToolId, A::Title] {
            string(&mut b, kind, "test");
        }
        string(&mut b, A::ReqIfVersion, "1.2");
        end(&mut b);
        let errors = errors(vec![types("DT", false), document(2), finish(b)]);
        let duplicate = errors
            .iter()
            .find(|e| e.message.contains("duplicate identifier"))
            .unwrap();
        assert_eq!(duplicate.location.as_ref().unwrap().span, Some(2..5));
        assert_eq!(duplicate.related[0].path, PathBuf::from("types"));
    }

    #[test]
    fn alternative_ids_are_external_not_global_declarations_or_ncnames() {
        let mut b = builder("alternate");
        begin(&mut b, NodeKind::Content, Some(AssociationKind::Content));
        for id in ["ONE", "TWO"] {
            begin(
                &mut b,
                NodeKind::SpecObjectType,
                Some(AssociationKind::SpecTypes),
            );
            metadata(&mut b, id);
            begin(
                &mut b,
                NodeKind::AlternativeId,
                Some(AssociationKind::AlternativeId),
            );
            string(&mut b, A::Identifier, "external: arbitrary ID");
            end(&mut b);
            end(&mut b);
        }
        end(&mut b);
        let store = Store::join(vec![finish(b), document(2)]).unwrap();
        assert!(store.find("external: arbitrary ID").is_none());
        assert_eq!(store.of_kind(NodeKind::AlternativeId).count(), 2);
    }

    #[test]
    fn missing_and_wrong_references_are_rejected_at_every_role() {
        for wrong in [false, true] {
            let resources = vec![
                objects(
                    "REQ",
                    if wrong { "DT" } else { "missing-type" },
                    if wrong { "TYPE" } else { "missing-def" },
                    &[""],
                ),
                types(if wrong { "REQ" } else { "missing-datatype" }, false),
                document(2),
            ];
            let errors = errors(resources);
            assert_eq!(errors.len(), 3, "{errors:?}");
            assert!(errors.iter().all(|e| e.message.contains(if wrong {
                "wrong kind"
            } else {
                "missing"
            })));
            assert!(errors.iter().all(|e| e.related.len() == usize::from(wrong)));
        }
    }

    #[test]
    fn inferred_class_rechecks_candidate_only_attributes_and_required_counts() {
        let errors = errors(vec![types("DT", true), document(2)]);
        assert!(errors.iter().any(|e| e.message.contains("MultiValued")
            && e.message.contains("AttributeDefinitionString")));
        let mut b = builder("enumeration");
        begin(&mut b, NodeKind::Content, Some(AssociationKind::Content));
        begin(
            &mut b,
            NodeKind::DatatypeDefinitionEnumeration,
            Some(AssociationKind::Datatypes),
        );
        metadata(&mut b, "DT");
        end(&mut b);
        end(&mut b);
        header(&mut b, "DOC", DATE, "1.2");
        let errors = super::tests::errors(vec![types("DT", false), finish(b)]);
        assert!(
            errors
                .iter()
                .any(|e| e.message.contains("MultiValued") && e.message.contains("Required"))
        );
    }

    #[test]
    fn inferred_definitions_require_common_shape_before_finishing() {
        for missing in ["Identifier", "LastChange", "Type"] {
            let mut b = builder("inferred");
            begin(&mut b, NodeKind::Content, Some(AssociationKind::Content));
            begin(
                &mut b,
                NodeKind::SpecObjectType,
                Some(AssociationKind::SpecTypes),
            );
            metadata(&mut b, "TYPE");
            emit(
                &mut b,
                Event::BeginNode {
                    class: NodeClass::UnresolvedAttributeDefinition,
                    role: Some(AssociationKind::SpecAttributes),
                },
            );
            if missing != "Identifier" {
                string(&mut b, A::Identifier, "ATTR");
            }
            if missing != "LastChange" {
                attr(&mut b, A::LastChange, Value::DateTime(DATE.into()));
            }
            if missing != "Type" {
                reference(&mut b, AssociationKind::Type, "DT");
            }
            let error = b.emit(Event::EndNode, 2..4).unwrap_err();
            assert!(error.message.contains(missing), "{error:?}");
            assert_eq!(b.emit(Event::EndNode, 0..1).unwrap_err(), error);
            assert!(b.finish().is_err());
        }
    }

    #[test]
    fn language_merge_does_not_hide_duplicates_in_a_root_session() {
        for previous_session in [false, true] {
            let mut b = builder("language");
            if previous_session {
                string(&mut b, A::Lang, "en");
                end(&mut b);
                begin(&mut b, NodeKind::Root, None);
            }
            b.emit(
                Event::Attribute {
                    kind: A::Lang,
                    value: Value::String("en".into()),
                },
                2..4,
            )
            .unwrap();
            let error = b
                .emit(
                    Event::Attribute {
                        kind: A::Lang,
                        value: Value::String("en".into()),
                    },
                    5..7,
                )
                .unwrap_err();
            assert!(error.message.contains("duplicate attribute Lang"));
            assert_eq!(error.location.unwrap().span, Some(5..7));
            assert_eq!(error.related[0].span, Some(2..4));
            assert!(b.finish().is_err());
        }
    }

    #[test]
    fn other_families_and_payloads_build_structurally_but_join_rejects_them() {
        let mut b = builder("unsupported");
        header(&mut b, "DOC", DATE, "1.2");
        begin(&mut b, NodeKind::Content, Some(AssociationKind::Content));
        begin(
            &mut b,
            NodeKind::DatatypeDefinitionEnumeration,
            Some(AssociationKind::Datatypes),
        );
        metadata(&mut b, "ENUM");
        end(&mut b);
        end(&mut b);
        begin(
            &mut b,
            NodeKind::ToolExtension,
            Some(AssociationKind::ToolExtensions),
        );
        emit(
            &mut b,
            Event::Payload {
                kind: PayloadKind::ForeignXml,
                content: "<vendor/>",
            },
        );
        end(&mut b);
        let errors = errors(vec![finish(b)]);
        assert_eq!(errors.len(), 1);
        assert!(
            errors
                .iter()
                .all(|e| e.message.contains("unsupported semantic family"))
        );
    }

    #[test]
    fn values_must_belong_to_objects_type_and_cannot_repeat_definitions() {
        let errors = errors(vec![
            objects("REQ", "OTHER", "ATTR", &["a", "b"]),
            types("DT", false),
            document(2),
        ]);
        assert_eq!(
            errors
                .iter()
                .filter(|e| e.message.contains("does not belong"))
                .count(),
            2
        );
        let duplicate = errors
            .iter()
            .find(|e| e.message.contains("duplicate value"))
            .unwrap();
        assert_eq!(duplicate.location.as_ref().unwrap().span, Some(1..2));
        assert_eq!(duplicate.related[0].span, Some(0..1));
    }

    #[test]
    fn unicode_scalar_length_empty_strings_and_negative_bounds() {
        for (text, max, valid) in [
            ("\u{e9}\u{1f600}", 2, true),
            ("\u{e9}\u{1f600}x", 2, false),
            ("e\u{301}", 1, false),
            ("", 0, true),
        ] {
            let result = Store::join(vec![
                objects("REQ", "TYPE", "ATTR", &[text]),
                types("DT", false),
                document(max),
            ]);
            assert_eq!(result.is_ok(), valid);
            if let Err(errors) = result {
                assert!(errors[0].message.contains("string length"));
            }
        }
        assert!(
            errors(vec![document(-1)])[0]
                .message
                .contains("nonnegative")
        );
    }

    #[test]
    fn timestamps_and_authored_version_are_semantically_validated() {
        for date in [
            "",
            "2026-02-29T12:00:00Z",
            "2024-02-30T12:00:00Z",
            "2026-13-01T12:00:00Z",
            "2026-07-31T24:00:00Z",
            "2026-07-31T12:00:00",
            "2026-07-31",
            "2026-07-31T12:00:00+24:00",
        ] {
            let mut b = builder("date");
            header(&mut b, "DOC", date, "1.2");
            assert!(errors(vec![finish(b)])[0].message.contains("RFC3339"));
        }
        for date in [
            "2024-02-29T23:59:59.123456789Z",
            "2026-07-31T12:00:00-05:30",
        ] {
            let mut b = builder("date");
            header(&mut b, "DOC", date, "1.2");
            assert!(Store::join(vec![finish(b)]).is_ok());
        }
        let mut b = builder("version");
        header(&mut b, "DOC", DATE, "1.0");
        assert!(
            errors(vec![finish(b)])[0]
                .message
                .contains("model version 1.2")
        );
    }

    #[test]
    fn xml_10_ncname_rules_are_not_ascii_or_rust_identifiers() {
        for identifier in [
            "_",
            "a-1.b",
            "\u{e9}",
            "\u{4e2d}\u{6587}",
            "\u{10000}",
            "\u{effff}",
            "a\u{b7}\u{300}\u{203f}",
            "\u{200c}",
        ] {
            let mut b = builder("identifier");
            header(&mut b, identifier, DATE, "1.2");
            assert!(Store::join(vec![finish(b)]).is_ok(), "{identifier:?}");
        }
        for identifier in [
            "",
            "1a",
            "a:b",
            ":a",
            "a b",
            "a\0",
            "\u{300}a",
            "\u{b7}",
            "\u{d7}",
            "\u{37e}",
            "\u{200b}",
            "\u{fdd0}",
            "\u{f0000}",
        ] {
            let mut b = builder("identifier");
            header(&mut b, identifier, DATE, "1.2");
            assert!(
                errors(vec![finish(b)])[0].message.contains("NCName"),
                "{identifier:?}"
            );
        }
    }

    #[test]
    fn caller_and_event_order_are_deterministic_not_sorted_by_path_or_id() {
        for reverse in [false, true] {
            let mut resources = vec![
                objects("ZZZ", "TYPE", "ATTR", &[""]),
                objects("AAA", "TYPE", "ATTR", &[""]),
                types("DT", false),
                document(2),
            ];
            if reverse {
                resources.reverse();
            }
            let store = Store::join(resources).unwrap();
            assert_eq!(
                store
                    .of_kind(NodeKind::SpecObject)
                    .map(|(_, n)| n.string(A::Identifier).unwrap())
                    .collect::<Vec<_>>(),
                if reverse {
                    ["AAA", "ZZZ"]
                } else {
                    ["ZZZ", "AAA"]
                }
            );
        }
        let invalid = || {
            errors(vec![
                objects("REQ", "missing", "missing", &[""]),
                types("missing", false),
                document(2),
            ])
        };
        let expected = invalid();
        for _ in 0..8 {
            assert_eq!(invalid(), expected);
        }
    }

    #[test]
    fn send_sync_and_diagnostic_contract() {
        fn send_sync<T: Send + Sync>() {}
        send_sync::<ResourceBuilder>();
        send_sync::<ResourceStore>();
        send_sync::<Store>();
        send_sync::<Diagnostic>();
        let error = Diagnostic::at("a.toml", Some(2..5), "invalid value");
        assert_eq!(error.to_string(), "a.toml:2..5: invalid value");
        assert_eq!(error.clone(), error);
        assert!(std::error::Error::source(&error).is_none());
        assert_eq!(
            Diagnostic::at("a.toml", None, "invalid value").to_string(),
            "a.toml: invalid value"
        );
    }
}
