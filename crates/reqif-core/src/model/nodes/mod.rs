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

use crate::model::ReqIfNodeKind;
use crate::model::spec::ReqIfNodeSpec;

pub use alternative_id::ReqIfAlternativeId;
pub use content::ReqIfContent;
pub use datatype_definition::ReqIfDatatypeDefinition;
pub use header::ReqIfHeader;
pub use identifiable::ReqIfIdentifiable;
pub use relation_group::ReqIfRelationGroup;
pub use root::ReqIfRoot;
pub use spec_object::ReqIfSpecObject;
pub use spec_relation::ReqIfSpecRelation;
pub use spec_type::ReqIfSpecType;
pub use specification::ReqIfSpecification;
pub use tool_extension::ReqIfToolExtension;

impl ReqIfNodeKind {
    pub const fn spec(self) -> ReqIfNodeSpec {
        match self {
            Self::Root => ReqIfNodeSpec::of::<ReqIfRoot>(),
            Self::Header => ReqIfNodeSpec::of::<ReqIfHeader>(),
            Self::Content => ReqIfNodeSpec::of::<ReqIfContent>(),
            Self::ToolExtension => ReqIfNodeSpec::of::<ReqIfToolExtension>(),
            Self::Identifiable => ReqIfNodeSpec::of::<ReqIfIdentifiable>(),
            Self::AlternativeId => ReqIfNodeSpec::of::<ReqIfAlternativeId>(),
            Self::SpecObject => ReqIfNodeSpec::of::<ReqIfSpecObject>(),
            Self::SpecRelation => ReqIfNodeSpec::of::<ReqIfSpecRelation>(),
            Self::SpecType => ReqIfNodeSpec::of::<ReqIfSpecType>(),
            Self::Specification => ReqIfNodeSpec::of::<ReqIfSpecification>(),
            Self::RelationGroup => ReqIfNodeSpec::of::<ReqIfRelationGroup>(),
            Self::DatatypeDefinition => ReqIfNodeSpec::of::<ReqIfDatatypeDefinition>(),
        }
    }
}
