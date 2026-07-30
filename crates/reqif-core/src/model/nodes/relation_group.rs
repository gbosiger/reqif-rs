use crate::model::kinds::ReqIfNodeKind;
use crate::model::schema::*;

pub struct ReqIfRelationGroup;

impl NodeSpecDefinition for ReqIfRelationGroup {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::RelationGroup;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
