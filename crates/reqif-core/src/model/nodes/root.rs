use crate::model::kinds::{ReqIfAttributeKind, ReqIfNodeKind, ReqIfValueKind};
use crate::model::schema::*;

pub struct ReqIfRoot;

impl NodeSpecDefinition for ReqIfRoot {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::Root;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[
        ReqIfAssociationSpec {
            kind: ReqIfNodeKind::Content,
            association_type: ReqIfAssociationType::Composite,
            cardinality: ReqIfCardinality::Required,
        },
        ReqIfAssociationSpec {
            kind: ReqIfNodeKind::Header,
            association_type: ReqIfAssociationType::Composite,
            cardinality: ReqIfCardinality::Required,
        },
        ReqIfAssociationSpec {
            kind: ReqIfNodeKind::ToolExtension,
            association_type: ReqIfAssociationType::Composite,
            cardinality: ReqIfCardinality::OptionalMany,
        },
    ];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[ReqIfAttributeSpec {
        kind: ReqIfAttributeKind::Lang,
        cardinality: ReqIfCardinality::Optional,
        datatype: ReqIfValueKind::String,
    }];
}
