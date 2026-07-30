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

use crate::model::kinds::ReqIfNodeKind;
use crate::model::schema::NodeSpec;

impl From<ReqIfNodeKind> for NodeSpec {
    fn from(kind: ReqIfNodeKind) -> Self {
        match kind {
            ReqIfNodeKind::Root => NodeSpec::of::<ReqIfRoot>(),
            ReqIfNodeKind::Header => NodeSpec::of::<ReqIfHeader>(),
            ReqIfNodeKind::Content => NodeSpec::of::<ReqIfContent>(),
            ReqIfNodeKind::ToolExtension => NodeSpec::of::<ReqIfToolExtension>(),
            ReqIfNodeKind::Identifiable => NodeSpec::of::<ReqIfIdentifiable>(),
            ReqIfNodeKind::AlternativeId => NodeSpec::of::<ReqIfAlternativeId>(),
            ReqIfNodeKind::SpecObject => NodeSpec::of::<ReqIfSpecObject>(),
            ReqIfNodeKind::SpecRelation => NodeSpec::of::<ReqIfSpecRelation>(),
            ReqIfNodeKind::SpecType => NodeSpec::of::<ReqIfSpecType>(),
            ReqIfNodeKind::Specification => NodeSpec::of::<ReqIfSpecification>(),
            ReqIfNodeKind::RelationGroup => NodeSpec::of::<ReqIfRelationGroup>(),
            ReqIfNodeKind::DatatypeDefinition => NodeSpec::of::<ReqIfDatatypeDefinition>(),
        }
    }
}
