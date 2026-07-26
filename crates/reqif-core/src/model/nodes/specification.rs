use crate::model::defs::ReqIfNodeKind;
use crate::model::spec::*;

pub struct ReqIfSpecification;

impl ReqIfNodeSpecDefinition for ReqIfSpecification {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::Specification;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
