pub mod alternative_id;
pub mod content;
pub mod datatype_definition;
pub mod header;
pub mod identifiable;
pub mod relation_group;
pub mod root;
pub mod spec_object;
pub mod spec_relation;
pub mod spec_type;
pub mod specification;
pub mod tool_extension;

pub use alternative_id::*;
pub use content::*;
pub use datatype_definition::*;
pub use header::*;
pub use identifiable::*;
pub use relation_group::*;
pub use root::*;
pub use spec_object::*;
pub use spec_relation::*;
pub use spec_type::*;
pub use specification::*;
pub use tool_extension::*;

use crate::model::defs::ReqIfNodeKind;
use crate::model::spec::ReqIfNodeSpec;

impl From<ReqIfNodeKind> for ReqIfNodeSpec {
    fn from(kind: ReqIfNodeKind) -> Self {
        match kind {
            ReqIfNodeKind::Root => ReqIfNodeSpec::of::<ReqIfRoot>(),
            ReqIfNodeKind::Header => ReqIfNodeSpec::of::<ReqIfHeader>(),
            ReqIfNodeKind::Content => ReqIfNodeSpec::of::<ReqIfContent>(),
            ReqIfNodeKind::ToolExtension => ReqIfNodeSpec::of::<ReqIfToolExtension>(),
            ReqIfNodeKind::Identifiable => ReqIfNodeSpec::of::<ReqIfIdentifiable>(),
            ReqIfNodeKind::AlternativeId => ReqIfNodeSpec::of::<ReqIfAlternativeId>(),
            ReqIfNodeKind::SpecObject => ReqIfNodeSpec::of::<ReqIfSpecObject>(),
            ReqIfNodeKind::SpecRelation => ReqIfNodeSpec::of::<ReqIfSpecRelation>(),
            ReqIfNodeKind::SpecType => ReqIfNodeSpec::of::<ReqIfSpecType>(),
            ReqIfNodeKind::Specification => ReqIfNodeSpec::of::<ReqIfSpecification>(),
            ReqIfNodeKind::RelationGroup => ReqIfNodeSpec::of::<ReqIfRelationGroup>(),
            ReqIfNodeKind::DatatypeDefinition => ReqIfNodeSpec::of::<ReqIfDatatypeDefinition>(),
        }
    }
}
