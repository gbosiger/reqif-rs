use crate::model::spec::*;
use crate::model::ReqIfNodeKind;

pub struct ReqIfContent;

impl ReqIfNodeSpec for ReqIfContent {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::Content;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[
        ReqIfAssociationSpec {
            kind: ReqIfNodeKind::DatatypeDefinition,
            association_type: ReqIfAssociationType::Composite,
            cardinality: ReqIfCardinality::OptionalMany,
        },
        ReqIfAssociationSpec {
            kind: ReqIfNodeKind::SpecType,
            association_type: ReqIfAssociationType::Composite,
            cardinality: ReqIfCardinality::OptionalMany,
        },
        ReqIfAssociationSpec {
            kind: ReqIfNodeKind::SpecObject,
            association_type: ReqIfAssociationType::Composite,
            cardinality: ReqIfCardinality::OptionalMany,
        },
        ReqIfAssociationSpec {
            kind: ReqIfNodeKind::SpecRelation,
            association_type: ReqIfAssociationType::Composite,
            cardinality: ReqIfCardinality::OptionalMany,
        },
        ReqIfAssociationSpec {
            kind: ReqIfNodeKind::Specification,
            association_type: ReqIfAssociationType::Composite,
            cardinality: ReqIfCardinality::OptionalMany,
        },
        ReqIfAssociationSpec {
            kind: ReqIfNodeKind::RelationGroup,
            association_type: ReqIfAssociationType::Composite,
            cardinality: ReqIfCardinality::OptionalMany,
        },
        ReqIfAssociationSpec {
            kind: ReqIfNodeKind::Identifiable,
            association_type: ReqIfAssociationType::Composite,
            cardinality: ReqIfCardinality::OptionalMany,
        },
    ];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
