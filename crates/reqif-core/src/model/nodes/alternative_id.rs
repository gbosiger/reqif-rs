use crate::model::defs::{ReqIfAttributeKind, ReqIfNodeKind, ReqIfValueKind};
use crate::model::spec::*;

pub struct ReqIfAlternativeId;

impl ReqIfNodeSpecDefinition for ReqIfAlternativeId {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::AlternativeId;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[ReqIfAssociationSpec {
        kind: ReqIfNodeKind::Identifiable,
        association_type: ReqIfAssociationType::Reference,
        cardinality: ReqIfCardinality::Required,
    }];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[ReqIfAttributeSpec {
        kind: ReqIfAttributeKind::Identifier,
        cardinality: ReqIfCardinality::Required,
        datatype: ReqIfValueKind::String,
    }];
}
