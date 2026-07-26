use crate::model::defs::ReqIfNodeKind;
use crate::model::spec::*;

pub struct ReqIfRelationGroup;

impl ReqIfNodeSpecDefinition for ReqIfRelationGroup {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::RelationGroup;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
