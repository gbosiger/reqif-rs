use crate::model::{ReqIfAttributeKind, ReqIfNodeKind, ReqIfValueKind};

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
    pub const fn min_occurs(self) -> usize {
        match self {
            Self::Optional | Self::OptionalMany => 0,
            Self::Required | Self::RequiredMany => 1,
        }
    }

    pub const fn max_occurs(self) -> Option<usize> {
        match self {
            Self::Optional | Self::Required => Some(1),
            Self::OptionalMany | Self::RequiredMany => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfAssociationType {
    Composite,
    Reference,
}

impl ReqIfAssociationType {
    pub const fn is_composite(self) -> bool {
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
    pub kind: ReqIfNodeKind,
    pub association_type: ReqIfAssociationType,
    pub cardinality: ReqIfCardinality,
}

pub trait ReqIfNodeSpecDefinition {
    const KIND: ReqIfNodeKind;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReqIfNodeSpec {
    pub kind: ReqIfNodeKind,
    pub associations: &'static [ReqIfAssociationSpec],
    pub attributes: &'static [ReqIfAttributeSpec],
}

impl ReqIfNodeSpec {
    pub const fn of<T: ReqIfNodeSpecDefinition>() -> Self {
        Self {
            kind: T::KIND,
            associations: T::ASSOCIATION_SPECS,
            attributes: T::ATTRIBUTE_SPECS,
        }
    }

    pub fn association_to(&self, target: ReqIfNodeKind) -> Option<ReqIfAssociationSpec> {
        self.associations
            .iter()
            .find(|association| association.kind == target)
            .copied()
    }

    pub fn can_move_to(&self, target: ReqIfNodeKind) -> bool {
        self.associations
            .iter()
            .any(|association| association.kind == target)
    }
}
