use crate::model::kinds::ReqIfNodeKind;
use crate::model::schema::*;

pub struct ReqIfSpecObject;

impl NodeSpecDefinition for ReqIfSpecObject {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::SpecObject;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
