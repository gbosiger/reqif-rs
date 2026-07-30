use crate::model::kinds::ReqIfNodeKind;
use crate::model::schema::*;

pub struct ReqIfSpecRelation;

impl NodeSpecDefinition for ReqIfSpecRelation {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::SpecRelation;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
