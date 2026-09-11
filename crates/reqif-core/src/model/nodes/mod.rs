//! Static ReqIF classes, not document instances. Only local properties are
//! declared here; inherited properties are resolved by the schema API.
//! Containment is authoritative, so inverse owner links are omitted.

use super::kinds::{ReqIfAssociationRole as R, ReqIfAttributeKind as A, ReqIfValueKind as V};
use super::schema::{
    NodeSpec, NodeSpecDefinition, ReqIfAssociationSpec, ReqIfAssociationType as AT,
    ReqIfAttributeSpec, ReqIfCardinality as C, ReqIfPayloadKind as P,
};

pub(crate) mod sealed {
    pub trait Sealed {}
}

// Generate the marker types, kind enumeration, and lookup from one declaration.
macro_rules! schema {
    ($($kind:ident => $marker:ident {
        abstract: $abstract:literal, base: $base:expr,
        attributes: [$($attr:ident: $value:ident $card:ident),* $(,)?],
        associations: [$($role:ident: $target:ident $ownership:ident $occurs:ident),* $(,)?],
        payload: $payload:ident
    })*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum ReqIfNodeKind { $($kind),* }

        impl ReqIfNodeKind {
            pub(crate) const ALL: &'static [Self] = &[$(Self::$kind),*];

            pub(crate) const fn spec(self) -> NodeSpec {
                match self {
                    $(Self::$kind => NodeSpec {
                        is_abstract: $abstract,
                        base: $base,
                        attributes: &[$(ReqIfAttributeSpec {
                            kind: A::$attr, datatype: V::$value, cardinality: C::$card,
                        }),*],
                        associations: &[$(ReqIfAssociationSpec {
                            role: R::$role, target: Self::$target,
                            association_type: AT::$ownership, cardinality: C::$occurs,
                        }),*],
                        payload: P::$payload,
                    }),*
                }
            }
        }

        $(
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
            pub struct $marker;
            impl sealed::Sealed for $marker {}
            impl NodeSpecDefinition for $marker {
                const KIND: ReqIfNodeKind = ReqIfNodeKind::$kind;
            }
        )*
    };
}

use ReqIfNodeKind as N;

schema! {
    Root => ReqIfRoot {
        abstract: false, base: None,
        attributes: [Lang: String Optional],
        associations: [
            Header: Header Composite Required,
            Content: Content Composite Required,
            ToolExtensions: ToolExtension Composite OptionalMany,
        ], payload: None
    }
    Header => ReqIfHeader {
        abstract: false, base: None,
        attributes: [
            Identifier: String Required, Comment: String Optional,
            CreationTime: DateTime Required, RepositoryId: String Optional,
            ReqIfToolId: String Required, ReqIfVersion: String Required,
            SourceToolId: String Required, Title: String Required,
        ], associations: [], payload: None
    }
    Content => ReqIfContent {
        abstract: false, base: None, attributes: [],
        associations: [
            Datatypes: DatatypeDefinition Composite OptionalMany,
            SpecTypes: SpecType Composite OptionalMany,
            SpecObjects: SpecObject Composite OptionalMany,
            SpecRelations: SpecRelation Composite OptionalMany,
            Specifications: Specification Composite OptionalMany,
            RelationGroups: RelationGroup Composite OptionalMany,
        ], payload: None
    }
    Identifiable => ReqIfIdentifiable {
        abstract: true, base: None,
        attributes: [
            Identifier: String Required, LongName: String Optional,
            Description: String Optional, LastChange: DateTime Required,
        ],
        associations: [AlternativeId: AlternativeId Composite Optional], payload: None
    }
    AlternativeId => ReqIfAlternativeId {
        abstract: false, base: None,
        attributes: [Identifier: String Required], associations: [], payload: None
    }
    AccessControlledElement => ReqIfAccessControlledElement {
        abstract: true, base: Some(N::Identifiable),
        attributes: [IsEditable: Boolean Optional], associations: [], payload: None
    }
    DatatypeDefinition => ReqIfDatatypeDefinition {
        abstract: true, base: Some(N::Identifiable),
        attributes: [], associations: [], payload: None
    }
    DatatypeDefinitionSimple => ReqIfDatatypeDefinitionSimple {
        abstract: true, base: Some(N::DatatypeDefinition),
        attributes: [], associations: [], payload: None
    }
    DatatypeDefinitionBoolean => ReqIfDatatypeDefinitionBoolean {
        abstract: false, base: Some(N::DatatypeDefinitionSimple),
        attributes: [], associations: [], payload: None
    }
    DatatypeDefinitionDate => ReqIfDatatypeDefinitionDate {
        abstract: false, base: Some(N::DatatypeDefinitionSimple),
        attributes: [], associations: [], payload: None
    }
    DatatypeDefinitionInteger => ReqIfDatatypeDefinitionInteger {
        abstract: false, base: Some(N::DatatypeDefinitionSimple),
        attributes: [Min: Integer Required, Max: Integer Required],
        associations: [], payload: None
    }
    DatatypeDefinitionReal => ReqIfDatatypeDefinitionReal {
        abstract: false, base: Some(N::DatatypeDefinitionSimple),
        attributes: [Min: Float Required, Max: Float Required, Accuracy: Integer Required],
        associations: [], payload: None
    }
    DatatypeDefinitionString => ReqIfDatatypeDefinitionString {
        abstract: false, base: Some(N::DatatypeDefinitionSimple),
        attributes: [MaxLength: Integer Required], associations: [], payload: None
    }
    DatatypeDefinitionXhtml => ReqIfDatatypeDefinitionXhtml {
        abstract: false, base: Some(N::DatatypeDefinitionSimple),
        attributes: [], associations: [], payload: None
    }
    DatatypeDefinitionEnumeration => ReqIfDatatypeDefinitionEnumeration {
        abstract: false, base: Some(N::DatatypeDefinition), attributes: [],
        associations: [SpecifiedValues: EnumValue Composite OptionalMany], payload: None
    }
    EnumValue => ReqIfEnumValue {
        abstract: false, base: Some(N::Identifiable), attributes: [],
        associations: [Properties: EmbeddedValue Composite Required], payload: None
    }
    EmbeddedValue => ReqIfEmbeddedValue {
        abstract: false, base: None,
        attributes: [Key: Integer Required, OtherContent: String Required],
        associations: [], payload: None
    }
    SpecType => ReqIfSpecType {
        abstract: true, base: Some(N::Identifiable), attributes: [],
        associations: [SpecAttributes: AttributeDefinition Composite OptionalMany], payload: None
    }
    SpecObjectType => ReqIfSpecObjectType {
        abstract: false, base: Some(N::SpecType),
        attributes: [], associations: [], payload: None
    }
    SpecRelationType => ReqIfSpecRelationType {
        abstract: false, base: Some(N::SpecType),
        attributes: [], associations: [], payload: None
    }
    SpecificationType => ReqIfSpecificationType {
        abstract: false, base: Some(N::SpecType),
        attributes: [], associations: [], payload: None
    }
    RelationGroupType => ReqIfRelationGroupType {
        abstract: false, base: Some(N::SpecType),
        attributes: [], associations: [], payload: None
    }
    AttributeDefinition => ReqIfAttributeDefinition {
        abstract: true, base: Some(N::AccessControlledElement),
        attributes: [], associations: [], payload: None
    }
    AttributeDefinitionSimple => ReqIfAttributeDefinitionSimple {
        abstract: true, base: Some(N::AttributeDefinition),
        attributes: [], associations: [], payload: None
    }
    AttributeDefinitionBoolean => ReqIfAttributeDefinitionBoolean {
        abstract: false, base: Some(N::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionBoolean LocalReference Required,
            DefaultValue: AttributeValueBoolean Composite Optional,
        ], payload: None
    }
    AttributeDefinitionDate => ReqIfAttributeDefinitionDate {
        abstract: false, base: Some(N::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionDate LocalReference Required,
            DefaultValue: AttributeValueDate Composite Optional,
        ], payload: None
    }
    AttributeDefinitionInteger => ReqIfAttributeDefinitionInteger {
        abstract: false, base: Some(N::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionInteger LocalReference Required,
            DefaultValue: AttributeValueInteger Composite Optional,
        ], payload: None
    }
    AttributeDefinitionReal => ReqIfAttributeDefinitionReal {
        abstract: false, base: Some(N::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionReal LocalReference Required,
            DefaultValue: AttributeValueReal Composite Optional,
        ], payload: None
    }
    AttributeDefinitionString => ReqIfAttributeDefinitionString {
        abstract: false, base: Some(N::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionString LocalReference Required,
            DefaultValue: AttributeValueString Composite Optional,
        ], payload: None
    }
    AttributeDefinitionXhtml => ReqIfAttributeDefinitionXhtml {
        abstract: false, base: Some(N::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionXhtml LocalReference Required,
            DefaultValue: AttributeValueXhtml Composite Optional,
        ], payload: None
    }
    AttributeDefinitionEnumeration => ReqIfAttributeDefinitionEnumeration {
        abstract: false, base: Some(N::AttributeDefinition),
        attributes: [MultiValued: Boolean Required],
        associations: [
            Type: DatatypeDefinitionEnumeration LocalReference Required,
            DefaultValue: AttributeValueEnumeration Composite Optional,
        ], payload: None
    }
    AttributeValue => ReqIfAttributeValue {
        abstract: true, base: None,
        attributes: [], associations: [], payload: None
    }
    AttributeValueSimple => ReqIfAttributeValueSimple {
        abstract: true, base: Some(N::AttributeValue),
        attributes: [], associations: [], payload: None
    }
    AttributeValueBoolean => ReqIfAttributeValueBoolean {
        abstract: false, base: Some(N::AttributeValueSimple),
        attributes: [TheValue: Boolean Required],
        associations: [Definition: AttributeDefinitionBoolean LocalReference Required], payload: None
    }
    AttributeValueDate => ReqIfAttributeValueDate {
        abstract: false, base: Some(N::AttributeValueSimple),
        attributes: [TheValue: DateTime Required],
        associations: [Definition: AttributeDefinitionDate LocalReference Required], payload: None
    }
    AttributeValueInteger => ReqIfAttributeValueInteger {
        abstract: false, base: Some(N::AttributeValueSimple),
        attributes: [TheValue: Integer Required],
        associations: [Definition: AttributeDefinitionInteger LocalReference Required], payload: None
    }
    AttributeValueReal => ReqIfAttributeValueReal {
        abstract: false, base: Some(N::AttributeValueSimple),
        attributes: [TheValue: Float Required],
        associations: [Definition: AttributeDefinitionReal LocalReference Required], payload: None
    }
    AttributeValueString => ReqIfAttributeValueString {
        abstract: false, base: Some(N::AttributeValueSimple),
        attributes: [TheValue: String Required],
        associations: [Definition: AttributeDefinitionString LocalReference Required], payload: None
    }
    AttributeValueEnumeration => ReqIfAttributeValueEnumeration {
        abstract: false, base: Some(N::AttributeValue), attributes: [],
        associations: [
            Definition: AttributeDefinitionEnumeration LocalReference Required,
            Values: EnumValue LocalReference OptionalMany,
        ], payload: None
    }
    AttributeValueXhtml => ReqIfAttributeValueXhtml {
        abstract: false, base: Some(N::AttributeValue),
        attributes: [IsSimplified: Boolean Optional],
        associations: [
            Definition: AttributeDefinitionXhtml LocalReference Required,
            TheValue: XhtmlContent Composite Required,
            OriginalValue: XhtmlContent Composite Optional,
        ], payload: None
    }
    SpecElementWithAttributes => ReqIfSpecElementWithAttributes {
        abstract: true, base: Some(N::Identifiable), attributes: [],
        associations: [Values: AttributeValue Composite OptionalMany], payload: None
    }
    SpecObject => ReqIfSpecObject {
        abstract: false, base: Some(N::SpecElementWithAttributes), attributes: [],
        associations: [Type: SpecObjectType LocalReference Required], payload: None
    }
    SpecRelation => ReqIfSpecRelation {
        abstract: false, base: Some(N::SpecElementWithAttributes), attributes: [],
        associations: [
            Type: SpecRelationType LocalReference Required,
            Source: SpecObject GlobalReference Required,
            Target: SpecObject GlobalReference Required,
        ], payload: None
    }
    Specification => ReqIfSpecification {
        abstract: false, base: Some(N::SpecElementWithAttributes), attributes: [],
        associations: [
            Type: SpecificationType LocalReference Required,
            Children: SpecHierarchy Composite OptionalMany,
        ], payload: None
    }
    SpecHierarchy => ReqIfSpecHierarchy {
        abstract: false, base: Some(N::AccessControlledElement),
        attributes: [IsTableInternal: Boolean Optional],
        associations: [
            Children: SpecHierarchy Composite OptionalMany,
            EditableAttributes: AttributeDefinition LocalReference OptionalMany,
            Object: SpecObject LocalReference Required,
        ], payload: None
    }
    RelationGroup => ReqIfRelationGroup {
        abstract: false, base: Some(N::Identifiable), attributes: [],
        associations: [
            Type: RelationGroupType LocalReference Required,
            SpecRelations: SpecRelation LocalReference OptionalMany,
            SourceSpecification: Specification GlobalReference Required,
            TargetSpecification: Specification GlobalReference Required,
        ], payload: None
    }
    XhtmlContent => ReqIfXhtmlContent {
        abstract: false, base: None,
        attributes: [], associations: [], payload: Xhtml
    }
    ToolExtension => ReqIfToolExtension {
        abstract: false, base: None,
        attributes: [], associations: [], payload: ForeignXml
    }
}
