use crate::model::kinds::*;
use std::marker::PhantomData;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfCardinality {
    // 0..1
    Optional,
    // 1
    Required,
    // 0..*
    OptionalMany,
    // 1..*
    RequiredMany,
}

impl ReqIfCardinality {
    pub const fn min_occurs(self) -> usize {
        match self {
            Self::Optional | Self::OptionalMany => 0,
            Self::Required | Self::RequiredMany => 1,
        }
    }

    pub const fn max_occurs(self) -> Option<usize> {
        match self {
            Self::Optional | Self::Required => Some(1),
            Self::OptionalMany | Self::RequiredMany => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfAssociationType {
    Composite,
    LocalReference,
    GlobalReference,
}

impl ReqIfAssociationType {
    pub const fn is_composite(self) -> bool {
        matches!(self, Self::Composite)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReqIfAttributeSpec {
    pub kind: ReqIfAttributeKind,
    pub cardinality: ReqIfCardinality,
    pub datatype: ReqIfValueKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReqIfAssociationSpec {
    pub role: ReqIfAssociationRole,
    pub target: ReqIfNodeKind,
    pub association_type: ReqIfAssociationType,
    pub cardinality: ReqIfCardinality,
}

/// A sealed marker for a class in the built-in, compile-time checked schema.
pub trait NodeSpecDefinition: super::nodes::sealed::Sealed {
    const KIND: ReqIfNodeKind;
}

/// Payloads are not ordinary scalar attributes. XML handling must preserve
/// namespace context; XHTML and vendor extensions have different content rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReqIfPayloadKind {
    None,
    Xhtml,
    ForeignXml,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct NodeSpec {
    pub is_abstract: bool,
    pub base: Option<ReqIfNodeKind>,
    pub associations: &'static [ReqIfAssociationSpec],
    pub attributes: &'static [ReqIfAttributeSpec],
    pub payload: ReqIfPayloadKind,
}

impl ReqIfNodeKind {
    pub const fn is_abstract(self) -> bool {
        self.spec().is_abstract
    }

    pub const fn base(self) -> Option<Self> {
        self.spec().base
    }

    pub const fn payload(self) -> ReqIfPayloadKind {
        self.spec().payload
    }

    /// Includes identity and all transitive bases.
    pub const fn is_a(self, expected: Self) -> bool {
        let mut current = Some(self);
        while let Some(kind) = current {
            if kind as usize == expected as usize {
                return true;
            }
            current = kind.base();
        }
        false
    }

    pub const fn association(self, role: ReqIfAssociationRole) -> Option<ReqIfAssociationSpec> {
        let mut current = Some(self);
        while let Some(kind) = current {
            let spec = kind.spec();
            let mut i = 0;
            while i < spec.associations.len() {
                if spec.associations[i].role as usize == role as usize {
                    return Some(spec.associations[i]);
                }
                i += 1;
            }
            current = spec.base;
        }
        None
    }

    pub const fn attribute(self, attribute: ReqIfAttributeKind) -> Option<ReqIfAttributeSpec> {
        let mut current = Some(self);
        while let Some(kind) = current {
            let spec = kind.spec();
            let mut i = 0;
            while i < spec.attributes.len() {
                if spec.attributes[i].kind as usize == attribute as usize {
                    return Some(spec.attributes[i]);
                }
                i += 1;
            }
            current = spec.base;
        }
        None
    }

    /// Local properties followed by inherited properties, without allocation.
    pub fn attributes(self) -> impl Iterator<Item = ReqIfAttributeSpec> {
        std::iter::successors(Some(self), |kind| kind.base())
            .flat_map(|kind| kind.spec().attributes.iter().copied())
    }

    pub fn associations(self) -> impl Iterator<Item = ReqIfAssociationSpec> {
        std::iter::successors(Some(self), |kind| kind.base())
            .flat_map(|kind| kind.spec().associations.iter().copied())
    }

    /// Whether a role accepts this concrete target. Reference resolution and
    /// occurrence counts are document constraints, not schema-class constraints.
    pub const fn accepts(self, role: ReqIfAssociationRole, target: Self) -> bool {
        match self.association(role) {
            Some(association) => !target.is_abstract() && target.is_a(association.target),
            None => false,
        }
    }

    pub const fn contains(self, role: ReqIfAssociationRole, target: Self) -> bool {
        match self.association(role) {
            Some(association) => {
                association.association_type.is_composite() && self.accepts(role, target)
            }
            None => false,
        }
    }
}

/// A checked association between two concrete schema classes.
///
/// Declare edges as `const` to reject invalid roles/targets at compile time.
/// Calling `new` outside a const context instead checks at runtime. This proves
/// schema compatibility, not that particular document instances exist.
///
/// ```
/// use reqif_core::model::{nodes::*, kinds::ReqIfAssociationRole as R, schema::SchemaEdge};
/// const DATATYPE: SchemaEdge<ReqIfContent, ReqIfDatatypeDefinitionString> =
///     SchemaEdge::new(R::Datatypes);
/// assert_eq!(DATATYPE.spec().target, ReqIfNodeKind::DatatypeDefinition);
/// ```
///
/// A relation cannot use an object type as its type:
/// ```compile_fail,E0080
/// use reqif_core::model::{nodes::*, kinds::ReqIfAssociationRole as R, schema::SchemaEdge};
/// const INVALID: SchemaEdge<ReqIfSpecRelation, ReqIfSpecObjectType> =
///     SchemaEdge::new(R::Type);
/// ```
///
/// Abstract classes cannot be instantiated in containment slots:
/// ```compile_fail,E0080
/// use reqif_core::model::{nodes::*, kinds::ReqIfAssociationRole as R, schema::SchemaEdge};
/// const INVALID: SchemaEdge<ReqIfContent, ReqIfDatatypeDefinition> =
///     SchemaEdge::new(R::Datatypes);
/// ```
///
/// The role must exist on the source class:
/// ```compile_fail,E0080
/// use reqif_core::model::{nodes::*, kinds::ReqIfAssociationRole as R, schema::SchemaEdge};
/// const INVALID: SchemaEdge<ReqIfRoot, ReqIfHeader> = SchemaEdge::new(R::Source);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchemaEdge<From: NodeSpecDefinition, To: NodeSpecDefinition> {
    spec: ReqIfAssociationSpec,
    marker: PhantomData<(From, To)>,
}

impl<From: NodeSpecDefinition, To: NodeSpecDefinition> SchemaEdge<From, To> {
    /// Panics if either endpoint is abstract, the role is absent, or its target
    /// is incompatible. In a const declaration this is a compilation error.
    pub const fn new(role: ReqIfAssociationRole) -> Self {
        assert!(
            !From::KIND.is_abstract(),
            "association source must be concrete"
        );
        assert!(
            From::KIND.accepts(role, To::KIND),
            "invalid association target or role"
        );
        let Some(spec) = From::KIND.association(role) else {
            panic!("missing association");
        };
        Self {
            spec,
            marker: PhantomData,
        }
    }

    pub const fn spec(&self) -> ReqIfAssociationSpec {
        self.spec
    }
}

// This is evaluated by rustc, including cargo check, not just by the test suite.
const _: () = validate_schema();

const fn validate_schema() {
    // Check the inheritance graph before calling any transitive lookup.
    let mut i = 0;
    while i < ReqIfNodeKind::ALL.len() {
        let mut current = ReqIfNodeKind::ALL[i].base();
        let mut depth = 0;
        while let Some(base) = current {
            assert!(base.is_abstract(), "a schema base must be abstract");
            depth += 1;
            assert!(depth < ReqIfNodeKind::ALL.len(), "inheritance cycle");
            current = base.base();
        }
        i += 1;
    }

    i = 0;
    while i < ReqIfNodeKind::ALL.len() {
        let kind = ReqIfNodeKind::ALL[i];
        let spec = kind.spec();
        let mut j = 0;
        while j < spec.attributes.len() {
            let attr = spec.attributes[j];
            if let Some(base) = spec.base {
                assert!(
                    base.attribute(attr.kind).is_none(),
                    "redeclared inherited attribute"
                );
            }
            let mut k = j + 1;
            while k < spec.attributes.len() {
                assert!(
                    attr.kind as usize != spec.attributes[k].kind as usize,
                    "duplicate attribute"
                );
                k += 1;
            }
            j += 1;
        }
        j = 0;
        while j < spec.associations.len() {
            let association = spec.associations[j];
            if let Some(base) = spec.base {
                assert!(
                    base.association(association.role).is_none(),
                    "redeclared inherited role"
                );
            }
            let mut k = j + 1;
            while k < spec.associations.len() {
                assert!(
                    association.role as usize != spec.associations[k].role as usize,
                    "duplicate role"
                );
                k += 1;
            }
            if !association.association_type.is_composite() {
                assert!(
                    association.target.is_a(ReqIfNodeKind::Identifiable),
                    "reference target must be identifiable"
                );
            }
            if matches!(association.role, ReqIfAssociationRole::DefaultValue) {
                assert!(
                    association.association_type.is_composite(),
                    "defaults must be contained"
                );
                let Some(definition) = association
                    .target
                    .association(ReqIfAssociationRole::Definition)
                else {
                    panic!("default value must reference its definition class");
                };
                assert!(
                    definition.target as usize == kind as usize,
                    "default value/definition mismatch"
                );
            }
            let mut has_concrete_target = false;
            k = 0;
            while k < ReqIfNodeKind::ALL.len() {
                let candidate = ReqIfNodeKind::ALL[k];
                if !candidate.is_abstract() && candidate.is_a(association.target) {
                    has_concrete_target = true;
                }
                k += 1;
            }
            assert!(has_concrete_target, "association has no concrete target");
            j += 1;
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ReqIfAssociationRole as R;
    use ReqIfAttributeKind as A;
    use ReqIfCardinality as C;
    use ReqIfNodeKind as N;

    #[test]
    fn every_concrete_family_member_fits_its_containment_slot() {
        for (owner, role, base, expected_count) in [
            (N::Content, R::Datatypes, N::DatatypeDefinition, 7),
            (N::Content, R::SpecTypes, N::SpecType, 4),
            (
                N::SpecObjectType,
                R::SpecAttributes,
                N::AttributeDefinition,
                7,
            ),
            (N::SpecObject, R::Values, N::AttributeValue, 7),
        ] {
            let members: Vec<_> = N::ALL
                .iter()
                .copied()
                .filter(|kind| !kind.is_abstract() && kind.is_a(base))
                .collect();
            assert_eq!(members.len(), expected_count);
            for member in members {
                assert!(
                    owner.contains(role, member),
                    "{owner:?} cannot contain {member:?}"
                );
            }
        }
    }

    #[test]
    fn inherited_identification_cannot_drift() {
        for &kind in N::ALL {
            if !kind.is_a(N::Identifiable) {
                continue;
            }
            for attr in N::Identifiable.attributes() {
                assert_eq!(kind.attribute(attr.kind), Some(attr), "{kind:?}");
                assert_eq!(kind.attributes().filter(|a| a.kind == attr.kind).count(), 1);
            }
            assert_eq!(
                kind.association(R::AlternativeId).unwrap().cardinality,
                C::Optional
            );
            assert_eq!(
                kind.associations()
                    .filter(|a| a.role == R::AlternativeId)
                    .count(),
                1
            );
        }
        assert!(N::AttributeDefinitionInteger.is_a(N::Identifiable));
        assert!(!N::Identifiable.is_a(N::AttributeDefinitionInteger));
    }

    #[test]
    fn element_types_are_category_specific() {
        let pairs = [
            (N::SpecObject, N::SpecObjectType),
            (N::SpecRelation, N::SpecRelationType),
            (N::Specification, N::SpecificationType),
            (N::RelationGroup, N::RelationGroupType),
        ];
        for (element, expected) in pairs {
            for (_, candidate) in pairs {
                assert_eq!(element.accepts(R::Type, candidate), candidate == expected);
            }
            assert!(!element.contains(R::Type, expected));
        }
    }

    #[test]
    fn definition_datatype_and_default_families_match() {
        for (definition, datatype, value) in [
            (
                N::AttributeDefinitionBoolean,
                N::DatatypeDefinitionBoolean,
                N::AttributeValueBoolean,
            ),
            (
                N::AttributeDefinitionDate,
                N::DatatypeDefinitionDate,
                N::AttributeValueDate,
            ),
            (
                N::AttributeDefinitionInteger,
                N::DatatypeDefinitionInteger,
                N::AttributeValueInteger,
            ),
            (
                N::AttributeDefinitionReal,
                N::DatatypeDefinitionReal,
                N::AttributeValueReal,
            ),
            (
                N::AttributeDefinitionString,
                N::DatatypeDefinitionString,
                N::AttributeValueString,
            ),
            (
                N::AttributeDefinitionEnumeration,
                N::DatatypeDefinitionEnumeration,
                N::AttributeValueEnumeration,
            ),
            (
                N::AttributeDefinitionXhtml,
                N::DatatypeDefinitionXhtml,
                N::AttributeValueXhtml,
            ),
        ] {
            assert!(definition.accepts(R::Type, datatype));
            assert!(definition.contains(R::DefaultValue, value));
            assert!(value.accepts(R::Definition, definition));
            assert!(
                !value
                    .associations()
                    .any(|a| a.target == N::SpecElementWithAttributes)
            );
        }
    }

    #[test]
    fn same_target_roles_have_independent_semantics() {
        let source = N::SpecRelation.association(R::Source).unwrap();
        let target = N::SpecRelation.association(R::Target).unwrap();
        assert_eq!(source.target, target.target);
        assert_ne!(source.role, target.role);
        assert_eq!(
            source.association_type,
            ReqIfAssociationType::GlobalReference
        );
        assert_eq!(
            N::SpecRelation
                .association(R::Type)
                .unwrap()
                .association_type,
            ReqIfAssociationType::LocalReference
        );
        assert_eq!(
            N::AttributeValueXhtml
                .association(R::TheValue)
                .unwrap()
                .cardinality,
            C::Required
        );
        assert_eq!(
            N::AttributeValueXhtml
                .association(R::OriginalValue)
                .unwrap()
                .cardinality,
            C::Optional
        );
    }

    #[test]
    fn relation_groups_and_payloads_follow_their_own_shapes() {
        assert!(!N::RelationGroup.is_a(N::SpecElementWithAttributes));
        assert!(N::RelationGroup.association(R::Values).is_none());
        assert_eq!(
            N::RelationGroup.attribute(A::LongName).unwrap().cardinality,
            C::Optional
        );
        for role in [R::SourceSpecification, R::TargetSpecification] {
            let spec = N::RelationGroup.association(role).unwrap();
            assert_eq!(spec.association_type, ReqIfAssociationType::GlobalReference);
            assert_eq!(spec.cardinality, C::Required);
        }
        assert_eq!(N::XhtmlContent.payload(), ReqIfPayloadKind::Xhtml);
        assert_eq!(N::ToolExtension.payload(), ReqIfPayloadKind::ForeignXml);
    }
}
