mod alternative_id;
mod content;
mod datatype_definition;
mod header;
mod identifiable;
mod relation_group;
mod root;
mod spec_object;
mod spec_relation;
mod spec_type;
mod specification;
mod tool_extension;

use crate::model::defs::ReqIfNodeKind;
use crate::model::spec::ReqIfNodeSpec;

impl ReqIfNodeKind {
    pub const fn spec(self) -> ReqIfNodeSpec {
        match self {
            Self::Root => ReqIfNodeSpec::of::<root::ReqIfRoot>(),
            Self::Header => ReqIfNodeSpec::of::<header::ReqIfHeader>(),
            Self::Content => ReqIfNodeSpec::of::<content::ReqIfContent>(),
            Self::ToolExtension => ReqIfNodeSpec::of::<tool_extension::ReqIfToolExtension>(),
            Self::Identifiable => ReqIfNodeSpec::of::<identifiable::ReqIfIdentifiable>(),
            Self::AlternativeId => ReqIfNodeSpec::of::<alternative_id::ReqIfAlternativeId>(),
            Self::SpecObject => ReqIfNodeSpec::of::<spec_object::ReqIfSpecObject>(),
            Self::SpecRelation => ReqIfNodeSpec::of::<spec_relation::ReqIfSpecRelation>(),
            Self::SpecType => ReqIfNodeSpec::of::<spec_type::ReqIfSpecType>(),
            Self::Specification => ReqIfNodeSpec::of::<specification::ReqIfSpecification>(),
            Self::RelationGroup => ReqIfNodeSpec::of::<relation_group::ReqIfRelationGroup>(),
            Self::DatatypeDefinition => {
                ReqIfNodeSpec::of::<datatype_definition::ReqIfDatatypeDefinition>()
            }
        }
    }
}
