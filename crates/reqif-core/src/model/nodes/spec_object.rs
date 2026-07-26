use crate::model::defs::ReqIfNodeKind;
use crate::model::spec::*;

pub struct ReqIfSpecObject;

impl ReqIfNodeSpecDefinition for ReqIfSpecObject {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::SpecObject;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
