use crate::model::spec::*;
use crate::model::{ReqIfAttributeKind, ReqIfNodeKind};

pub struct ReqIfRelationGroup;

impl ReqIfNodeSpec for ReqIfRelationGroup {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::RelationGroup;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
