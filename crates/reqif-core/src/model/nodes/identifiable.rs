use crate::model::kinds::{ReqIfAttributeKind, ReqIfNodeKind, ReqIfValueKind};
use crate::model::schema::*;

pub struct ReqIfIdentifiable;

impl NodeSpecDefinition for ReqIfIdentifiable {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::Identifiable;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[ReqIfAssociationSpec {
        kind: ReqIfNodeKind::AlternativeId,
        association_type: ReqIfAssociationType::Composite,
        cardinality: ReqIfCardinality::OptionalMany,
    }];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[
        ReqIfAttributeSpec {
            kind: ReqIfAttributeKind::Identifier,
            cardinality: ReqIfCardinality::Required,
            datatype: ReqIfValueKind::String,
        },
        ReqIfAttributeSpec {
            kind: ReqIfAttributeKind::LongName,
            cardinality: ReqIfCardinality::Optional,
            datatype: ReqIfValueKind::String,
        },
        ReqIfAttributeSpec {
            kind: ReqIfAttributeKind::Description,
            cardinality: ReqIfCardinality::Optional,
            datatype: ReqIfValueKind::String,
        },
        ReqIfAttributeSpec {
            kind: ReqIfAttributeKind::LastChange,
            cardinality: ReqIfCardinality::Required,
            datatype: ReqIfValueKind::DateTime,
        },
    ];
}
