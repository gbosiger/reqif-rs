use crate::model::spec::*;
use crate::model::{ReqIfAttributeKind, ReqIfNodeKind};

pub struct ReqIfDatatypeDefinition;

impl ReqIfNodeSpec for ReqIfDatatypeDefinition {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::DatatypeDefinition;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
