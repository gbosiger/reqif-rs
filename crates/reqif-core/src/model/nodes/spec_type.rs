use crate::model::kinds::ReqIfNodeKind;
use crate::model::schema::*;

pub struct ReqIfSpecType;

impl NodeSpecDefinition for ReqIfSpecType {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::SpecType;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
