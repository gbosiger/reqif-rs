use crate::model::spec::*;
use crate::model::{ReqIfAttributeKind, ReqIfNodeKind};

pub struct ReqIfToolExtension;

impl ReqIfNodeSpec for ReqIfToolExtension {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::ToolExtension;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
