use crate::model::kinds::ReqIfNodeKind;
use crate::model::schema::*;

pub struct ReqIfToolExtension;

impl NodeSpecDefinition for ReqIfToolExtension {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::ToolExtension;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
