#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfNodeKind {
    AlternativeId,
    Content,
    DatatypeDefinition,
    Header,
    Identifiable,
    RelationGroup,
    Root,
    SpecObject,
    SpecRelation,
    SpecType,
    Specification,
    ToolExtension,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfAbstractKind {
    Identifiable,
    SpecObject,
    SpecRelation,
    SpecType,
    Specification,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfAttributeKind {
    Description,
    Identifier,
    Lang,
    LastChange,
    LongName,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfValueKind {
    DateTime,
    String,
}
