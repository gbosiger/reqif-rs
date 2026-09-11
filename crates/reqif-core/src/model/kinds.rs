pub use super::nodes::ReqIfNodeKind;

/// A property's identity is independent of its target node kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfAssociationKind {
    Header,
    Content,
    ToolExtensions,
    Datatypes,
    SpecTypes,
    SpecObjects,
    SpecRelations,
    Specifications,
    RelationGroups,
    AlternativeId,
    SpecAttributes,
    SpecifiedValues,
    Properties,
    Values,
    Type,
    Definition,
    DefaultValue,
    Source,
    Target,
    SourceSpecification,
    TargetSpecification,
    Children,
    EditableAttributes,
    Object,
    TheValue,
    OriginalValue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfAttributeKind {
    Accuracy,
    Comment,
    CreationTime,
    Description,
    Identifier,
    IsEditable,
    IsSimplified,
    IsTableInternal,
    Key,
    Lang,
    LastChange,
    LongName,
    Max,
    MaxLength,
    Min,
    MultiValued,
    OtherContent,
    RepositoryId,
    ReqIfToolId,
    ReqIfVersion,
    SourceToolId,
    TheValue,
    Title,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfValueKind {
    Boolean,
    DateTime,
    Float,
    Integer,
    String,
}
