use crate::model::kinds::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReqIfAttributeSpec {
    pub kind: ReqIfAttributeKind,
    pub cardinality: ReqIfCardinalityKind,
    pub datatype: ReqIfValueKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReqIfAssociationSpec {
    pub kind: ReqIfAssociationKind,
    pub target: ReqIfNodeKind,
    pub association_type: ReqIfAssociationTypeKind,
    pub cardinality: ReqIfCardinalityKind,
}

impl ReqIfNodeKind {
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
