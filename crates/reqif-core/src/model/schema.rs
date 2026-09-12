use crate::model::kinds::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfCardinality {
    // 0..1
    Optional,
    // 1
    Required,
    // 0..*
    OptionalMany,
    // 1..*
    RequiredMany,
}

impl ReqIfCardinality {
    pub fn min_occurs(self) -> usize {
        match self {
            Self::Optional | Self::OptionalMany => 0,
            Self::Required | Self::RequiredMany => 1,
        }
    }

    pub fn max_occurs(self) -> Option<usize> {
        match self {
            Self::Optional | Self::Required => Some(1),
            Self::OptionalMany | Self::RequiredMany => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfAssociationType {
    Composite,
    LocalReference,
    GlobalReference,
}

impl ReqIfAssociationType {
    pub fn is_composite(self) -> bool {
        matches!(self, Self::Composite)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReqIfAttributeSpec {
    pub kind: ReqIfAttributeKind,
    pub cardinality: ReqIfCardinality,
    pub datatype: ReqIfValueKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReqIfAssociationSpec {
    pub role: ReqIfAssociationKind,
    pub target: ReqIfNodeKind,
    pub association_type: ReqIfAssociationType,
    pub cardinality: ReqIfCardinality,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct NodeSpec {
    pub is_abstract: bool,
    pub base: Option<ReqIfNodeKind>,
    pub associations: &'static [ReqIfAssociationSpec],
    pub attributes: &'static [ReqIfAttributeSpec],
    pub payload: ReqIfPayloadKind,
}

impl ReqIfNonAbstractNodeKind {
    pub fn is_a(self, expected: ReqIfNodeKind) -> bool {
        self.kind().is_a(expected)
    }

    pub fn association(self, role: ReqIfAssociationKind) -> Option<ReqIfAssociationSpec> {
        self.kind().association(role)
    }

    pub fn attribute(self, attribute: ReqIfAttributeKind) -> Option<ReqIfAttributeSpec> {
        self.kind().attribute(attribute)
    }
}

impl ReqIfNodeKind {
    pub(crate) fn concrete() -> impl Iterator<Item = ReqIfNonAbstractNodeKind> {
        Self::CONCRETE_REGISTRY.iter().copied()
    }

    pub const fn is_abstract(self) -> bool {
        self.spec().is_abstract
    }

    pub(crate) fn base(self) -> Option<Self> {
        self.spec().base
    }

    pub(crate) fn payload(self) -> ReqIfPayloadKind {
        self.spec().payload
    }

    /// Includes identity and all transitive bases.
    pub fn is_a(self, expected: Self) -> bool {
        std::iter::successors(Some(self), |kind| kind.base()).any(|kind| kind == expected)
    }

    pub fn association(self, role: ReqIfAssociationKind) -> Option<ReqIfAssociationSpec> {
        std::iter::successors(Some(self), |kind| kind.base()).find_map(|kind| {
            kind.spec()
                .associations
                .iter()
                .copied()
                .find(|association| association.role == role)
        })
    }

    pub fn attribute(self, attribute: ReqIfAttributeKind) -> Option<ReqIfAttributeSpec> {
        std::iter::successors(Some(self), |kind| kind.base()).find_map(|kind| {
            kind.spec()
                .attributes
                .iter()
                .copied()
                .find(|spec| spec.kind == attribute)
        })
    }

    pub fn attributes(self) -> impl Iterator<Item = ReqIfAttributeSpec> {
        std::iter::successors(Some(self), |kind| kind.base())
            .flat_map(|kind| kind.spec().attributes.iter().copied())
    }

    pub fn associations(self) -> impl Iterator<Item = ReqIfAssociationSpec> {
        std::iter::successors(Some(self), |kind| kind.base())
            .flat_map(|kind| kind.spec().associations.iter().copied())
    }

    /// Whether a role accepts this concrete target. Reference resolution and
    /// occurrence counts are document constraints, not schema-class constraints.
    pub fn accepts(self, role: ReqIfAssociationKind, target: ReqIfNonAbstractNodeKind) -> bool {
        match self.association(role) {
            Some(association) => target.is_a(association.target),
            None => false,
        }
    }

    pub fn contains(self, role: ReqIfAssociationKind, target: ReqIfNonAbstractNodeKind) -> bool {
        match self.association(role) {
            Some(association) => {
                association.association_type.is_composite() && self.accepts(role, target)
            }
            None => false,
        }
    }
}
