use crate::model::kinds::*;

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
    pub fn min_occurs(self) -> usize {
        match self {
            Self::Optional | Self::OptionalMany => 0,
            Self::Required | Self::RequiredMany => 1,
        }
    }

    pub fn max_occurs(self) -> Option<usize> {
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
    pub fn is_composite(self) -> bool {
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
    pub role: ReqIfAssociationKind,
    pub target: ReqIfNodeKind,
    pub association_type: ReqIfAssociationType,
    pub cardinality: ReqIfCardinality,
}

/// A schema node known to be concrete rather than abstract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReqIfNonAbstractNodeKind(ReqIfNodeKind);

impl ReqIfNonAbstractNodeKind {
    pub(crate) const fn new(kind: ReqIfNodeKind) -> Self {
        assert!(!kind.is_abstract(), "non-abstract kind must be concrete");
        Self(kind)
    }

    pub fn kind(self) -> ReqIfNodeKind {
        self.0
    }

    pub fn is_a(self, expected: ReqIfNodeKind) -> bool {
        self.0.is_a(expected)
    }

    pub fn association(self, role: ReqIfAssociationKind) -> Option<ReqIfAssociationSpec> {
        self.0.association(role)
    }

    pub fn attribute(self, attribute: ReqIfAttributeKind) -> Option<ReqIfAttributeSpec> {
        self.0.attribute(attribute)
    }
}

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

const CONCRETE_COUNT: usize = concrete_count();

const fn concrete_registry() -> [ReqIfNonAbstractNodeKind; CONCRETE_COUNT] {
    let mut concrete = [ReqIfNonAbstractNodeKind::new(ReqIfNodeKind::Root); CONCRETE_COUNT];
    let mut count = 0;
    let mut index = 0;
    while index < ReqIfNodeKind::ALL.len() {
        let kind = ReqIfNodeKind::ALL[index];
        if !kind.is_abstract() {
            concrete[count] = ReqIfNonAbstractNodeKind::new(kind);
            count += 1;
        }
        index += 1;
    }
    concrete
}

impl TryFrom<ReqIfNodeKind> for ReqIfNonAbstractNodeKind {
    type Error = ReqIfNodeKind;

    fn try_from(kind: ReqIfNodeKind) -> Result<Self, Self::Error> {
        if kind.is_abstract() {
            Err(kind)
        } else {
            Ok(Self(kind))
        }
    }
}

impl From<ReqIfNonAbstractNodeKind> for ReqIfNodeKind {
    fn from(kind: ReqIfNonAbstractNodeKind) -> Self {
        kind.0
    }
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
    const CONCRETE_REGISTRY: [ReqIfNonAbstractNodeKind; CONCRETE_COUNT] = concrete_registry();

    pub(crate) fn concrete() -> impl Iterator<Item = ReqIfNonAbstractNodeKind> {
        Self::CONCRETE_REGISTRY.iter().copied()
    }

    pub const fn is_abstract(self) -> bool {
        self.spec().is_abstract
    }

    pub fn base(self) -> Option<Self> {
        self.spec().base
    }

    pub fn payload(self) -> ReqIfPayloadKind {
        self.spec().payload
    }

    /// Includes identity and all transitive bases.
    pub fn is_a(self, expected: Self) -> bool {
        std::iter::successors(Some(self), |kind| kind.base()).any(|kind| kind == expected)
    }

    pub fn association(self, role: ReqIfAssociationKind) -> Option<ReqIfAssociationSpec> {
        std::iter::successors(Some(self), |kind| kind.base()).find_map(|kind| {
            kind.spec()
                .associations
                .iter()
                .copied()
                .find(|association| association.role == role)
        })
    }

    pub fn attribute(self, attribute: ReqIfAttributeKind) -> Option<ReqIfAttributeSpec> {
        std::iter::successors(Some(self), |kind| kind.base()).find_map(|kind| {
            kind.spec()
                .attributes
                .iter()
                .copied()
                .find(|spec| spec.kind == attribute)
        })
    }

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
    pub fn accepts(self, role: ReqIfAssociationKind, target: ReqIfNonAbstractNodeKind) -> bool {
        match self.association(role) {
            Some(association) => target.is_a(association.target),
            None => false,
        }
    }

    pub fn contains(self, role: ReqIfAssociationKind, target: ReqIfNonAbstractNodeKind) -> bool {
        match self.association(role) {
            Some(association) => {
                association.association_type.is_composite() && self.accepts(role, target)
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ReqIfAssociationKind as R;
    use ReqIfAttributeKind as A;
    use ReqIfCardinality as C;
    use ReqIfNodeKind as N;

    #[test]
    fn inheritance_bases_are_abstract_and_acyclic() {
        for &kind in N::ALL {
            let mut current = kind.base();
            let mut seen = Vec::new();
            while let Some(base) = current {
                assert!(base.is_abstract(), "{kind:?} has concrete base {base:?}");
                assert!(!seen.contains(&base), "inheritance cycle at {base:?}");
                seen.push(base);
                current = base.base();
            }
        }
    }

    #[test]
    fn non_abstract_node_kinds_reject_abstract_classes() {
        assert!(ReqIfNonAbstractNodeKind::try_from(N::Identifiable).is_err());
        assert!(ReqIfNonAbstractNodeKind::try_from(N::SpecObject).is_ok());
    }

    #[test]
    fn concrete_registry_matches_non_abstract_schema_kinds() {
        let concrete: Vec<_> = N::concrete().map(ReqIfNonAbstractNodeKind::kind).collect();
        let expected: Vec<_> = N::ALL
            .iter()
            .copied()
            .filter(|kind| !kind.is_abstract())
            .collect();
        assert_eq!(concrete, expected);
    }

    #[test]
    fn local_attributes_are_unique_and_not_redeclared() {
        for &kind in N::ALL {
            let spec = kind.spec();
            for (index, attribute) in spec.attributes.iter().enumerate() {
                assert!(
                    spec.attributes[index + 1..]
                        .iter()
                        .all(|other| other.kind != attribute.kind),
                    "duplicate attribute {:?} on {kind:?}",
                    attribute.kind
                );
                if let Some(base) = spec.base {
                    assert!(
                        base.attribute(attribute.kind).is_none(),
                        "{kind:?} redeclares inherited attribute {:?}",
                        attribute.kind
                    );
                }
            }
        }
    }

    #[test]
    fn local_associations_are_unique_and_not_redeclared() {
        for &kind in N::ALL {
            let spec = kind.spec();
            for (index, association) in spec.associations.iter().enumerate() {
                assert!(
                    spec.associations[index + 1..]
                        .iter()
                        .all(|other| other.role != association.role),
                    "duplicate role {:?} on {kind:?}",
                    association.role
                );
                if let Some(base) = spec.base {
                    assert!(
                        base.association(association.role).is_none(),
                        "{kind:?} redeclares inherited role {:?}",
                        association.role
                    );
                }
            }
        }
    }

    #[test]
    fn reference_targets_are_identifiable() {
        for &kind in N::ALL {
            for association in kind.associations() {
                if !association.association_type.is_composite() {
                    assert!(
                        association.target.is_a(N::Identifiable),
                        "{kind:?} role {:?} targets {:?}, not Identifiable",
                        association.role,
                        association.target
                    );
                }
            }
        }
    }

    #[test]
    fn default_values_are_contained_and_match_definitions() {
        for &kind in N::ALL {
            for association in kind.associations() {
                if association.role != R::DefaultValue {
                    continue;
                }
                assert!(association.association_type.is_composite());
                let definition = association
                    .target
                    .association(R::Definition)
                    .expect("default value target must have a Definition role");
                assert_eq!(definition.target, kind);
            }
        }
    }

    #[test]
    fn every_association_has_a_concrete_target() {
        for &kind in N::ALL {
            for association in kind.associations() {
                assert!(
                    N::ALL
                        .iter()
                        .any(|candidate| !candidate.is_abstract()
                            && candidate.is_a(association.target)),
                    "{kind:?} role {:?} has no concrete target",
                    association.role
                );
            }
        }
    }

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
                    owner.contains(role, member.try_into().unwrap()),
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
                let candidate = candidate.try_into().unwrap();
                assert_eq!(
                    element.accepts(R::Type, candidate),
                    candidate.kind() == expected
                );
            }
            assert!(!element.contains(R::Type, expected.try_into().unwrap()));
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
            assert!(definition.accepts(R::Type, datatype.try_into().unwrap()));
            assert!(definition.contains(R::DefaultValue, value.try_into().unwrap()));
            assert!(value.accepts(R::Definition, definition.try_into().unwrap()));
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
