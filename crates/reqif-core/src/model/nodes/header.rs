use crate::model::defs::{ReqIfAttributeKind, ReqIfNodeKind, ReqIfValueKind};
use crate::model::spec::*;

pub struct ReqIfHeader;

impl ReqIfNodeSpecDefinition for ReqIfHeader {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::Header;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[ReqIfAssociationSpec {
        kind: ReqIfNodeKind::Root,
        association_type: ReqIfAssociationType::Reference,
        cardinality: ReqIfCardinality::Required,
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
    ];
}
