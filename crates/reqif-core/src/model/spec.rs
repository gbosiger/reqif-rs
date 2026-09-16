use super::kinds::*;
use super::schema::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NodeSpecData {
    base: Option<ReqIfAbstractNodeKind>,
    pub associations: &'static [ReqIfAssociationSpec],
    pub attributes: &'static [ReqIfAttributeSpec],
    pub payload: ReqIfPayloadKind,
}

macro_rules! schema_abstract_nodes {
    ($($kind:ident {
        base: $base:expr,
        attributes: [$($attr:ident: $value:ident $card:ident),* $(,)?],
        associations: [$($assoc:ident: $target:ident $ownership:ident $occurs:ident),* $(,)?]
    })*) => {

        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub(crate) enum ReqIfAbstractNodeKind { $($kind),* }

        impl ReqIfAbstractNodeKind {
            const ALL_NODE_SPECS: &'static [NodeSpecData] = &[$(NodeSpecData {
                base: $base,
                associations: &[$(ReqIfAssociationSpec {
                    kind: ReqIfAssociationKind::$assoc, target: ReqIfNodeKind::$target,
                    association_type: ReqIfAssociationTypeKind::$ownership, cardinality: ReqIfCardinalityKind::$occurs,
                }),*],
                attributes: &[$(ReqIfAttributeSpec {
                    kind: ReqIfAttributeKind::$attr, datatype: ReqIfValueKind::$value, cardinality: ReqIfCardinalityKind::$card,
                }),*],
                payload: ReqIfPayloadKind::None,
            }),*];

            const fn spec(self) -> NodeSpecData {
                Self::ALL_NODE_SPECS[self as usize]
            }
        }
    };
}

macro_rules! schema_concrete_nodes {
    ($($kind:ident {
        base: $base:expr,
        attributes: [$($attr:ident: $value:ident $card:ident),* $(,)?],
        associations: [$($assoc:ident: $target:ident $ownership:ident $occurs:ident),* $(,)?],
        payload: $payload:ident
    })*) => {

        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum ReqIfNodeKind { $($kind),* }

        impl ReqIfNodeKind {
            const ALL: &'static [NodeSpecData] = &[$(NodeSpecData {
            base: $base,
            associations: &[$(ReqIfAssociationSpec {
                kind: ReqIfAssociationKind::$assoc, target: ReqIfNodeKind::$target,
                association_type: ReqIfAssociationTypeKind::$ownership, cardinality: ReqIfCardinalityKind::$occurs,
            }),*],
            attributes: &[$(ReqIfAttributeSpec {
                kind: ReqIfAttributeKind::$attr, datatype: ReqIfValueKind::$value, cardinality: ReqIfCardinalityKind::$card,
            }),*],
            payload: ReqIfPayloadKind::$payload,
            }),*];

            pub(crate) const fn spec(self) -> NodeSpecData {
                Self::ALL[self as usize]
            }
        }
    };
}

schema_concrete_nodes! {
    Root {
        base: None,
        attributes: [Lang: String Optional],
        associations: [
            Header: Header Composite Required,
            Content: Content Composite Required,
            ToolExtensions: ToolExtension Composite OptionalMany,
        ], payload: None
    }
    Header {
        base: None,
        attributes: [
            Identifier: String Required, Comment: String Optional,
            CreationTime: DateTime Required, RepositoryId: String Optional,
            ReqIfToolId: String Required, ReqIfVersion: String Required,
            SourceToolId: String Required, Title: String Required,
        ], associations: [], payload: None
    }
    Content {
        base: None, attributes: [],
        associations: [
            Datatypes: DatatypeDefinition Composite OptionalMany,
            SpecTypes: SpecType Composite OptionalMany,
            SpecObjects: SpecObject Composite OptionalMany,
            SpecRelations: SpecRelation Composite OptionalMany,
            Specifications: Specification Composite OptionalMany,
            RelationGroups: RelationGroup Composite OptionalMany,
        ], payload: None
    }
    AlternativeId {
        base: None,
        attributes: [Identifier: String Required], associations: [], payload: None
    }
    DatatypeDefinitionBoolean {
        base: Some(ReqIfAbstractNodeKind::DatatypeDefinitionSimple),
        attributes: [], associations: [], payload: None
    }
    DatatypeDefinitionDate {
        base: Some(ReqIfAbstractNodeKind::DatatypeDefinitionSimple),
        attributes: [], associations: [], payload: None
    }
    DatatypeDefinitionInteger {
        base: Some(ReqIfAbstractNodeKind::DatatypeDefinitionSimple),
        attributes: [Min: Integer Required, Max: Integer Required],
        associations: [], payload: None
    }
    DatatypeDefinitionReal {
        base: Some(ReqIfAbstractNodeKind::DatatypeDefinitionSimple),
        attributes: [Min: Float Required, Max: Float Required, Accuracy: Integer Required],
        associations: [], payload: None
    }
    DatatypeDefinitionString {
        base: Some(ReqIfAbstractNodeKind::DatatypeDefinitionSimple),
        attributes: [MaxLength: Integer Required], associations: [], payload: None
    }
    DatatypeDefinitionXhtml {
        base: Some(ReqIfAbstractNodeKind::DatatypeDefinitionSimple),
        attributes: [], associations: [], payload: None
    }
    DatatypeDefinitionEnumeration {
        base: Some(ReqIfAbstractNodeKind::DatatypeDefinition), attributes: [],
        associations: [SpecifiedValues: EnumValue Composite OptionalMany], payload: None
    }
    EnumValue {
        base: Some(ReqIfAbstractNodeKind::Identifiable), attributes: [],
        associations: [Properties: EmbeddedValue Composite Required], payload: None
    }
    EmbeddedValue {
        base: None,
        attributes: [Key: Integer Required, OtherContent: String Required],
        associations: [], payload: None
    }
    SpecObjectType {
        base: Some(ReqIfAbstractNodeKind::SpecType),
        attributes: [], associations: [], payload: None
    }
    SpecRelationType {
        base: Some(ReqIfAbstractNodeKind::SpecType),
        attributes: [], associations: [], payload: None
    }
    SpecificationType {
        base: Some(ReqIfAbstractNodeKind::SpecType),
        attributes: [], associations: [], payload: None
    }
    RelationGroupType {
        base: Some(ReqIfAbstractNodeKind::SpecType),
        attributes: [], associations: [], payload: None
    }
    AttributeDefinitionBoolean {
        base: Some(ReqIfAbstractNodeKind::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionBoolean LocalReference Required,
            DefaultValue: AttributeValueBoolean Composite Optional,
        ], payload: None
    }
    AttributeDefinitionDate {
        base: Some(ReqIfAbstractNodeKind::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionDate LocalReference Required,
            DefaultValue: AttributeValueDate Composite Optional,
        ], payload: None
    }
    AttributeDefinitionInteger {
        base: Some(ReqIfAbstractNodeKind::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionInteger LocalReference Required,
            DefaultValue: AttributeValueInteger Composite Optional,
        ], payload: None
    }
    AttributeDefinitionReal {
        base: Some(ReqIfAbstractNodeKind::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionReal LocalReference Required,
            DefaultValue: AttributeValueReal Composite Optional,
        ], payload: None
    }
    AttributeDefinitionString {
        base: Some(ReqIfAbstractNodeKind::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionString LocalReference Required,
            DefaultValue: AttributeValueString Composite Optional,
        ], payload: None
    }
    AttributeDefinitionXhtml {
        base: Some(ReqIfAbstractNodeKind::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionXhtml LocalReference Required,
            DefaultValue: AttributeValueXhtml Composite Optional,
        ], payload: None
    }
    AttributeDefinitionEnumeration {
        base: Some(ReqIfAbstractNodeKind::AttributeDefinition),
        attributes: [MultiValued: Boolean Required],
        associations: [
            Type: DatatypeDefinitionEnumeration LocalReference Required,
            DefaultValue: AttributeValueEnumeration Composite Optional,
        ], payload: None
    }
    AttributeValueBoolean {
        base: Some(ReqIfAbstractNodeKind::AttributeValueSimple),
        attributes: [TheValue: Boolean Required],
        associations: [Definition: AttributeDefinitionBoolean LocalReference Required], payload: None
    }
    AttributeValueDate {
        base: Some(ReqIfAbstractNodeKind::AttributeValueSimple),
        attributes: [TheValue: DateTime Required],
        associations: [Definition: AttributeDefinitionDate LocalReference Required], payload: None
    }
    AttributeValueInteger {
        base: Some(ReqIfAbstractNodeKind::AttributeValueSimple),
        attributes: [TheValue: Integer Required],
        associations: [Definition: AttributeDefinitionInteger LocalReference Required], payload: None
    }
    AttributeValueReal {
        base: Some(ReqIfAbstractNodeKind::AttributeValueSimple),
        attributes: [TheValue: Float Required],
        associations: [Definition: AttributeDefinitionReal LocalReference Required], payload: None
    }
    AttributeValueString {
        base: Some(ReqIfAbstractNodeKind::AttributeValueSimple),
        attributes: [TheValue: String Required],
        associations: [Definition: AttributeDefinitionString LocalReference Required], payload: None
    }
    AttributeValueEnumeration {
        base: Some(ReqIfAbstractNodeKind::AttributeValue), attributes: [],
        associations: [
            Definition: AttributeDefinitionEnumeration LocalReference Required,
            Values: EnumValue LocalReference OptionalMany,
        ], payload: None
    }
    AttributeValueXhtml {
        base: Some(ReqIfAbstractNodeKind::AttributeValue),
        attributes: [IsSimplified: Boolean Optional],
        associations: [
            Definition: AttributeDefinitionXhtml LocalReference Required,
            TheValue: XhtmlContent Composite Required,
            OriginalValue: XhtmlContent Composite Optional,
        ], payload: None
    }
    SpecObject {
        base: Some(ReqIfAbstractNodeKind::SpecElementWithAttributes), attributes: [],
        associations: [Type: SpecObjectType LocalReference Required], payload: None
    }
    SpecRelation {
        base: Some(ReqIfAbstractNodeKind::SpecElementWithAttributes), attributes: [],
        associations: [
            Type: SpecRelationType LocalReference Required,
            Source: SpecObject GlobalReference Required,
            Target: SpecObject GlobalReference Required,
        ], payload: None
    }
    Specification {
        base: Some(ReqIfAbstractNodeKind::SpecElementWithAttributes), attributes: [],
        associations: [
            Type: SpecificationType LocalReference Required,
            Children: SpecHierarchy Composite OptionalMany,
        ], payload: None
    }
    SpecHierarchy {
        base: Some(ReqIfAbstractNodeKind::AccessControlledElement),
        attributes: [IsTableInternal: Boolean Optional],
        associations: [
            Children: SpecHierarchy Composite OptionalMany,
            EditableAttributes: AttributeDefinition LocalReference OptionalMany,
            Object: SpecObject LocalReference Required,
        ], payload: None
    }
    RelationGroup {
        base: Some(ReqIfAbstractNodeKind::Identifiable), attributes: [],
        associations: [
            Type: RelationGroupType LocalReference Required,
            SpecRelations: SpecRelation LocalReference OptionalMany,
            SourceSpecification: Specification GlobalReference Required,
            TargetSpecification: Specification GlobalReference Required,
        ], payload: None
    }
    XhtmlContent {
        base: None,
        attributes: [], associations: [], payload: Xhtml
    }
    ToolExtension {
        base: None,
        attributes: [], associations: [], payload: ForeignXml
    }
}

schema_abstract_nodes! {
    Identifiable {
        base: None,
        attributes: [
            Identifier: String Required, LongName: String Optional,
            Description: String Optional, LastChange: DateTime Required,
        ],
        associations: [AlternativeId: AlternativeId Composite Optional]
    }
    AccessControlledElement {
        base: Some(ReqIfAbstractNodeKind::Identifiable),
        attributes: [IsEditable: Boolean Optional], associations: []
    }
    DatatypeDefinition {
        base: Some(ReqIfAbstractNodeKind::Identifiable),
        attributes: [], associations: []
    }
    DatatypeDefinitionSimple {
        base: Some(ReqIfAbstractNodeKind::DatatypeDefinition),
        attributes: [], associations: []
    }
    SpecType {
        base: Some(ReqIfAbstractNodeKind::Identifiable), attributes: [],
        associations: [SpecAttributes: AttributeDefinition Composite OptionalMany]
    }
    AttributeDefinition {
        base: Some(ReqIfAbstractNodeKind::AccessControlledElement),
        attributes: [], associations: []
    }
    AttributeDefinitionSimple {
        base: Some(ReqIfAbstractNodeKind::AttributeDefinition),
        attributes: [], associations: []
    }
    AttributeValue {
        base: None,
        attributes: [], associations: []
    }
    AttributeValueSimple {
        base: Some(ReqIfAbstractNodeKind::AttributeValue),
        attributes: [], associations: []
    }
    SpecElementWithAttributes {
        base: Some(ReqIfAbstractNodeKind::Identifiable), attributes: [],
        associations: [Values: AttributeValue Composite OptionalMany]
    }
}
