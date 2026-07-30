use crate::model::kinds::ReqIfNodeKind;
use crate::model::schema::*;

pub struct ReqIfSpecification;

impl NodeSpecDefinition for ReqIfSpecification {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::Specification;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
