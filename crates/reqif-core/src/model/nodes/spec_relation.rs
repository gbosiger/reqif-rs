use crate::model::spec::*;
use crate::model::{ReqIfAttributeKind, ReqIfNodeKind};

pub struct ReqIfSpecRelation;

impl ReqIfNodeSpec for ReqIfSpecRelation {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::SpecRelation;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
