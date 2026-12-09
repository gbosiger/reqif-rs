//! Backend-independent model operations. Events are consumed immediately; a
//! parser need not allocate a second document-shaped representation or event log.

use std::{borrow::Cow, ops::Range};

use crate::{
    model::{
        ReqIfAssociationKind, ReqIfAssociationSpec, ReqIfAttributeKind, ReqIfAttributeSpec,
        ReqIfNodeKind, ReqIfNonAbstractNodeKind, ReqIfPayloadKind, ReqIfValueKind,
    },
    store::Diagnostic,
};

/// Unresolved definitions are builder state only. Their concrete class is selected
/// from the referenced datatype at join, never exposed in a validated document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeClass {
    Concrete(ReqIfNonAbstractNodeKind),
    UnresolvedAttributeDefinition,
}

impl NodeClass {
    pub(crate) fn schema_kind(self) -> ReqIfNodeKind {
        match self {
            Self::Concrete(kind) => kind.kind(),
            Self::UnresolvedAttributeDefinition => ReqIfNodeKind::AttributeDefinition,
        }
    }

    pub fn attribute(self, kind: ReqIfAttributeKind) -> Option<ReqIfAttributeSpec> {
        match self {
            Self::Concrete(class) => class.attribute(kind),
            Self::UnresolvedAttributeDefinition => ReqIfNodeKind::concrete()
                .filter(|class| class.is_a(ReqIfNodeKind::AttributeDefinition))
                .find_map(|class| class.attribute(kind)),
        }
    }

    /// For an inferred class this only describes a candidate association. Its
    /// concrete target must be checked again after class selection at join.
    pub fn association(self, role: ReqIfAssociationKind) -> Option<ReqIfAssociationSpec> {
        match self {
            Self::Concrete(class) => class.association(role),
            Self::UnresolvedAttributeDefinition => ReqIfNodeKind::concrete()
                .filter(|class| class.is_a(ReqIfNodeKind::AttributeDefinition))
                .find_map(|class| class.association(role)),
        }
    }
}

/// Scalars share one representation between borrowed events and owned storage.
#[derive(Debug, Clone, PartialEq)]
pub enum Value<'a> {
    String(Cow<'a, str>),
    Boolean(bool),
    Integer(i64),
    Float(f64),
    DateTime(Cow<'a, str>),
}

impl Value<'_> {
    pub const fn kind(&self) -> ReqIfValueKind {
        match self {
            Self::String(_) => ReqIfValueKind::String,
            Self::Boolean(_) => ReqIfValueKind::Boolean,
            Self::Integer(_) => ReqIfValueKind::Integer,
            Self::Float(_) => ReqIfValueKind::Float,
            Self::DateTime(_) => ReqIfValueKind::DateTime,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) | Self::DateTime(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_owned(self) -> Value<'static> {
        match self {
            Self::String(value) => Value::String(Cow::Owned(value.into_owned())),
            Self::DateTime(value) => Value::DateTime(Cow::Owned(value.into_owned())),
            Self::Boolean(value) => Value::Boolean(value),
            Self::Integer(value) => Value::Integer(value),
            Self::Float(value) => Value::Float(value),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event<'a> {
    BeginNode {
        class: NodeClass,
        role: Option<ReqIfAssociationKind>,
    },
    Attribute {
        kind: ReqIfAttributeKind,
        value: Value<'a>,
    },
    Reference {
        role: ReqIfAssociationKind,
        identifier: &'a str,
    },
    Payload {
        kind: ReqIfPayloadKind,
        content: &'a str,
    },
    EndNode,
}

pub trait EventSink {
    fn emit(&mut self, event: Event<'_>, span: Range<usize>) -> Result<(), Diagnostic>;
}

/// Translates every event's location uniformly, including future node families.
/// The adapter remains responsible for translating its own syntax diagnostics.
/// Events with translated offsets outside the `usize` range are rejected before
/// calling the wrapped sink.
pub struct OffsetSink<'a, S: EventSink + ?Sized> {
    pub sink: &'a mut S,
    pub offset: usize,
}

impl<S: EventSink + ?Sized> EventSink for OffsetSink<'_, S> {
    fn emit(&mut self, event: Event<'_>, span: Range<usize>) -> Result<(), Diagnostic> {
        let offset = self.offset;
        let shift = |position: usize| {
            position.checked_add(offset).ok_or_else(|| Diagnostic {
                message: format!("event span {span:?} overflows at source offset {offset}"),
                location: None,
                related: Vec::new(),
            })
        };
        self.sink.emit(event, shift(span.start)?..shift(span.end)?)
    }
}
