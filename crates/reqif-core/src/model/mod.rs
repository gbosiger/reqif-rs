mod location;
mod nodes;
mod spec;

pub const REQIF_SPEC_VERSION: &str = "1.2";

pub fn reqif_spec_version() -> &'static str {
    REQIF_SPEC_VERSION
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ReqIfNodeKind {
    None,
    Done,
    Root,
    Header,
    Content,
    ToolExtension,
    AlternativeId,
    DatatypeDefinition,
    SpecType,
    SpecObject,
    SpecRelation,
    Specification,
    RelationGroup,
    Identifiable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfAttributeKind {
    None,
    Lang,
    Id,
    Identifier,
    LongName,
    Description,
    LastChange,
    Version,
    Comment,
    Source,
    Target,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfFacetKind {
    CompositeAssociation(ReqIfNodeKind),
    Association(ReqIfNodeKind),
    Attribute(ReqIfAttributeKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfValueKind {
    String,
    Xhtml,
    DateTime,
    Boolean,
    Real,
    Integer,
    Enumeration,
}
