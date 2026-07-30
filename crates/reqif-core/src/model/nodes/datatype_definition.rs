use crate::model::kinds::ReqIfNodeKind;
use crate::model::schema::*;

pub struct ReqIfDatatypeDefinition;

impl NodeSpecDefinition for ReqIfDatatypeDefinition {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::DatatypeDefinition;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
