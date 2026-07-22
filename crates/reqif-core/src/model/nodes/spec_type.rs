use crate::model::spec::*;
use crate::model::{ReqIfAttributeKind, ReqIfNodeKind};

pub struct ReqIfSpecType;

impl ReqIfNodeSpec for ReqIfSpecType {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::SpecType;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
