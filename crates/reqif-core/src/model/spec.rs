//! Static ReqIF classes, not document instances. Only local properties are
//! declared here; inherited properties are resolved by the schema API.
//! Containment is authoritative, so inverse owner links are omitted.

use super::kinds::{ReqIfAssociationKind as R, ReqIfAttributeKind as A, ReqIfValueKind as V};
use super::{
    kinds::{ReqIfNonAbstractNodeKind, ReqIfPayloadKind as P},
    schema::{
        NodeSpec, ReqIfAssociationSpec, ReqIfAssociationType as AT, ReqIfAttributeSpec,
        ReqIfCardinality as C,
    },
};

// Generate the kind enumeration and lookup from one declaration.
macro_rules! schema {
    ($($kind:ident {
        abstract: $abstract:literal, base: $base:expr,
        attributes: [$($attr:ident: $value:ident $card:ident),* $(,)?],
        associations: [$($role:ident: $target:ident $ownership:ident $occurs:ident),* $(,)?],
        payload: $payload:ident
    })*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum ReqIfNodeKind { $($kind),* }

        impl ReqIfNodeKind {
            pub(super) const ALL: &'static [Self] = &[$(Self::$kind),*];
            pub(super) const CONCRETE_COUNT: usize = Self::concrete_count();
            pub(super) const CONCRETE_REGISTRY: &'static [ReqIfNonAbstractNodeKind; Self::CONCRETE_COUNT] = &Self::concrete_registry();

            const fn concrete_count() -> usize {
                let mut count = 0;
                let mut index = 0;
                while index < ReqIfNodeKind::ALL.len() {
                    if !ReqIfNodeKind::ALL[index].is_abstract() {
                        count += 1;
                    }
                    index += 1;
                }
                count
            }

            const fn concrete_registry() -> [ReqIfNonAbstractNodeKind; Self::CONCRETE_COUNT] {
                let mut concrete = [ReqIfNonAbstractNodeKind::new(ReqIfNodeKind::Root).expect("root is not abstract"); Self::CONCRETE_COUNT];
                let mut count = 0;
                let mut index = 0;
                while index < Self::ALL.len() {
                    let kind = Self::ALL[index];
                    if !kind.is_abstract() {
                        concrete[count] = ReqIfNonAbstractNodeKind::new(kind).expect("non-abstract kind");
                        count += 1;
                    }
                    index += 1;
                }
                concrete
            }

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

    };
}

use ReqIfNodeKind as N;

schema! {
    Root {
        abstract: false, base: None,
        attributes: [Lang: String Optional],
        associations: [
            Header: Header Composite Required,
            Content: Content Composite Required,
            ToolExtensions: ToolExtension Composite OptionalMany,
        ], payload: None
    }
    Header {
        abstract: false, base: None,
        attributes: [
            Identifier: String Required, Comment: String Optional,
            CreationTime: DateTime Required, RepositoryId: String Optional,
            ReqIfToolId: String Required, ReqIfVersion: String Required,
            SourceToolId: String Required, Title: String Required,
        ], associations: [], payload: None
    }
    Content {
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
    Identifiable {
        abstract: true, base: None,
        attributes: [
            Identifier: String Required, LongName: String Optional,
            Description: String Optional, LastChange: DateTime Required,
        ],
        associations: [AlternativeId: AlternativeId Composite Optional], payload: None
    }
    AlternativeId {
        abstract: false, base: None,
        attributes: [Identifier: String Required], associations: [], payload: None
    }
    AccessControlledElement {
        abstract: true, base: Some(N::Identifiable),
        attributes: [IsEditable: Boolean Optional], associations: [], payload: None
    }
    DatatypeDefinition {
        abstract: true, base: Some(N::Identifiable),
        attributes: [], associations: [], payload: None
    }
    DatatypeDefinitionSimple {
        abstract: true, base: Some(N::DatatypeDefinition),
        attributes: [], associations: [], payload: None
    }
    DatatypeDefinitionBoolean {
        abstract: false, base: Some(N::DatatypeDefinitionSimple),
        attributes: [], associations: [], payload: None
    }
    DatatypeDefinitionDate {
        abstract: false, base: Some(N::DatatypeDefinitionSimple),
        attributes: [], associations: [], payload: None
    }
    DatatypeDefinitionInteger {
        abstract: false, base: Some(N::DatatypeDefinitionSimple),
        attributes: [Min: Integer Required, Max: Integer Required],
        associations: [], payload: None
    }
    DatatypeDefinitionReal {
        abstract: false, base: Some(N::DatatypeDefinitionSimple),
        attributes: [Min: Float Required, Max: Float Required, Accuracy: Integer Required],
        associations: [], payload: None
    }
    DatatypeDefinitionString {
        abstract: false, base: Some(N::DatatypeDefinitionSimple),
        attributes: [MaxLength: Integer Required], associations: [], payload: None
    }
    DatatypeDefinitionXhtml {
        abstract: false, base: Some(N::DatatypeDefinitionSimple),
        attributes: [], associations: [], payload: None
    }
    DatatypeDefinitionEnumeration {
        abstract: false, base: Some(N::DatatypeDefinition), attributes: [],
        associations: [SpecifiedValues: EnumValue Composite OptionalMany], payload: None
    }
    EnumValue {
        abstract: false, base: Some(N::Identifiable), attributes: [],
        associations: [Properties: EmbeddedValue Composite Required], payload: None
    }
    EmbeddedValue {
        abstract: false, base: None,
        attributes: [Key: Integer Required, OtherContent: String Required],
        associations: [], payload: None
    }
    SpecType {
        abstract: true, base: Some(N::Identifiable), attributes: [],
        associations: [SpecAttributes: AttributeDefinition Composite OptionalMany], payload: None
    }
    SpecObjectType {
        abstract: false, base: Some(N::SpecType),
        attributes: [], associations: [], payload: None
    }
    SpecRelationType {
        abstract: false, base: Some(N::SpecType),
        attributes: [], associations: [], payload: None
    }
    SpecificationType {
        abstract: false, base: Some(N::SpecType),
        attributes: [], associations: [], payload: None
    }
    RelationGroupType {
        abstract: false, base: Some(N::SpecType),
        attributes: [], associations: [], payload: None
    }
    AttributeDefinition {
        abstract: true, base: Some(N::AccessControlledElement),
        attributes: [], associations: [], payload: None
    }
    AttributeDefinitionSimple {
        abstract: true, base: Some(N::AttributeDefinition),
        attributes: [], associations: [], payload: None
    }
    AttributeDefinitionBoolean {
        abstract: false, base: Some(N::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionBoolean LocalReference Required,
            DefaultValue: AttributeValueBoolean Composite Optional,
        ], payload: None
    }
    AttributeDefinitionDate {
        abstract: false, base: Some(N::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionDate LocalReference Required,
            DefaultValue: AttributeValueDate Composite Optional,
        ], payload: None
    }
    AttributeDefinitionInteger {
        abstract: false, base: Some(N::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionInteger LocalReference Required,
            DefaultValue: AttributeValueInteger Composite Optional,
        ], payload: None
    }
    AttributeDefinitionReal {
        abstract: false, base: Some(N::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionReal LocalReference Required,
            DefaultValue: AttributeValueReal Composite Optional,
        ], payload: None
    }
    AttributeDefinitionString {
        abstract: false, base: Some(N::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionString LocalReference Required,
            DefaultValue: AttributeValueString Composite Optional,
        ], payload: None
    }
    AttributeDefinitionXhtml {
        abstract: false, base: Some(N::AttributeDefinitionSimple), attributes: [],
        associations: [
            Type: DatatypeDefinitionXhtml LocalReference Required,
            DefaultValue: AttributeValueXhtml Composite Optional,
        ], payload: None
    }
    AttributeDefinitionEnumeration {
        abstract: false, base: Some(N::AttributeDefinition),
        attributes: [MultiValued: Boolean Required],
        associations: [
            Type: DatatypeDefinitionEnumeration LocalReference Required,
            DefaultValue: AttributeValueEnumeration Composite Optional,
        ], payload: None
    }
    AttributeValue {
        abstract: true, base: None,
        attributes: [], associations: [], payload: None
    }
    AttributeValueSimple {
        abstract: true, base: Some(N::AttributeValue),
        attributes: [], associations: [], payload: None
    }
    AttributeValueBoolean {
        abstract: false, base: Some(N::AttributeValueSimple),
        attributes: [TheValue: Boolean Required],
        associations: [Definition: AttributeDefinitionBoolean LocalReference Required], payload: None
    }
    AttributeValueDate {
        abstract: false, base: Some(N::AttributeValueSimple),
        attributes: [TheValue: DateTime Required],
        associations: [Definition: AttributeDefinitionDate LocalReference Required], payload: None
    }
    AttributeValueInteger {
        abstract: false, base: Some(N::AttributeValueSimple),
        attributes: [TheValue: Integer Required],
        associations: [Definition: AttributeDefinitionInteger LocalReference Required], payload: None
    }
    AttributeValueReal {
        abstract: false, base: Some(N::AttributeValueSimple),
        attributes: [TheValue: Float Required],
        associations: [Definition: AttributeDefinitionReal LocalReference Required], payload: None
    }
    AttributeValueString {
        abstract: false, base: Some(N::AttributeValueSimple),
        attributes: [TheValue: String Required],
        associations: [Definition: AttributeDefinitionString LocalReference Required], payload: None
    }
    AttributeValueEnumeration {
        abstract: false, base: Some(N::AttributeValue), attributes: [],
        associations: [
            Definition: AttributeDefinitionEnumeration LocalReference Required,
            Values: EnumValue LocalReference OptionalMany,
        ], payload: None
    }
    AttributeValueXhtml {
        abstract: false, base: Some(N::AttributeValue),
        attributes: [IsSimplified: Boolean Optional],
        associations: [
            Definition: AttributeDefinitionXhtml LocalReference Required,
            TheValue: XhtmlContent Composite Required,
            OriginalValue: XhtmlContent Composite Optional,
        ], payload: None
    }
    SpecElementWithAttributes {
        abstract: true, base: Some(N::Identifiable), attributes: [],
        associations: [Values: AttributeValue Composite OptionalMany], payload: None
    }
    SpecObject {
        abstract: false, base: Some(N::SpecElementWithAttributes), attributes: [],
        associations: [Type: SpecObjectType LocalReference Required], payload: None
    }
    SpecRelation {
        abstract: false, base: Some(N::SpecElementWithAttributes), attributes: [],
        associations: [
            Type: SpecRelationType LocalReference Required,
            Source: SpecObject GlobalReference Required,
            Target: SpecObject GlobalReference Required,
        ], payload: None
    }
    Specification {
        abstract: false, base: Some(N::SpecElementWithAttributes), attributes: [],
        associations: [
            Type: SpecificationType LocalReference Required,
            Children: SpecHierarchy Composite OptionalMany,
        ], payload: None
    }
    SpecHierarchy {
        abstract: false, base: Some(N::AccessControlledElement),
        attributes: [IsTableInternal: Boolean Optional],
        associations: [
            Children: SpecHierarchy Composite OptionalMany,
            EditableAttributes: AttributeDefinition LocalReference OptionalMany,
            Object: SpecObject LocalReference Required,
        ], payload: None
    }
    RelationGroup {
        abstract: false, base: Some(N::Identifiable), attributes: [],
        associations: [
            Type: RelationGroupType LocalReference Required,
            SpecRelations: SpecRelation LocalReference OptionalMany,
            SourceSpecification: Specification GlobalReference Required,
            TargetSpecification: Specification GlobalReference Required,
        ], payload: None
    }
    XhtmlContent {
        abstract: false, base: None,
        attributes: [], associations: [], payload: Xhtml
    }
    ToolExtension {
        abstract: false, base: None,
        attributes: [], associations: [], payload: ForeignXml
    }
}
