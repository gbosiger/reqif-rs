use crate::model::defs::ReqIfNodeKind;
use crate::model::spec::*;

pub struct ReqIfSpecType;

impl ReqIfNodeSpecDefinition for ReqIfSpecType {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::SpecType;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
