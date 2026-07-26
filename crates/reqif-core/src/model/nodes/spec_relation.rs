use crate::model::defs::ReqIfNodeKind;
use crate::model::spec::*;

pub struct ReqIfSpecRelation;

impl ReqIfNodeSpecDefinition for ReqIfSpecRelation {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::SpecRelation;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
