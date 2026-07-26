use crate::model::defs::ReqIfNodeKind;
use crate::model::spec::*;

pub struct ReqIfToolExtension;

impl ReqIfNodeSpecDefinition for ReqIfToolExtension {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::ToolExtension;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
