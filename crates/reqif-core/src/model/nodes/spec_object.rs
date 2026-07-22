use crate::model::spec::*;
use crate::model::{ReqIfAttributeKind, ReqIfNodeKind};

pub struct ReqIfSpecObject;

impl ReqIfNodeSpec for ReqIfSpecObject {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::SpecObject;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
