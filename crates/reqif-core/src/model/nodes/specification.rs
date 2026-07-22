use crate::model::spec::*;
use crate::model::{ReqIfAttributeKind, ReqIfNodeKind};

pub struct ReqIfSpecification;

impl ReqIfNodeSpec for ReqIfSpecification {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::Specification;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
