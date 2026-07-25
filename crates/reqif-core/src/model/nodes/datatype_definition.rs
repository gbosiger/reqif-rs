use crate::model::defs::ReqIfNodeKind;
use crate::model::spec::*;

pub struct ReqIfDatatypeDefinition;

impl ReqIfNodeSpecDefinition for ReqIfDatatypeDefinition {
    const KIND: ReqIfNodeKind = ReqIfNodeKind::DatatypeDefinition;
    const ASSOCIATION_SPECS: &'static [ReqIfAssociationSpec] = &[];
    const ATTRIBUTE_SPECS: &'static [ReqIfAttributeSpec] = &[];
}
