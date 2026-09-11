//! Authoring names only. Property legality and shape come from the core model.

use reqif_core::model::kinds::{
    ReqIfAssociationKind as R, ReqIfAttributeKind as A, ReqIfNodeKind as N,
};

pub(crate) fn attribute(name: &str) -> Option<A> {
    Some(match name {
        "accuracy" => A::Accuracy,
        "comment" => A::Comment,
        "creation_time" => A::CreationTime,
        "description" => A::Description,
        "identifier" => A::Identifier,
        "is_editable" => A::IsEditable,
        "is_simplified" => A::IsSimplified,
        "is_table_internal" => A::IsTableInternal,
        "key" => A::Key,
        "lang" => A::Lang,
        "last_change" => A::LastChange,
        "long_name" => A::LongName,
        "max" => A::Max,
        "max_length" => A::MaxLength,
        "min" => A::Min,
        "multi_valued" => A::MultiValued,
        "other_content" => A::OtherContent,
        "repository_id" => A::RepositoryId,
        "reqif_tool_id" => A::ReqIfToolId,
        "reqif_version" => A::ReqIfVersion,
        "source_tool_id" => A::SourceToolId,
        "the_value" | "value" => A::TheValue,
        "title" => A::Title,
        _ => return None,
    })
}

pub(crate) fn role(name: &str) -> Option<R> {
    Some(match name {
        "header" => R::Header,
        "content" => R::Content,
        "tool_extensions" => R::ToolExtensions,
        "datatypes" => R::Datatypes,
        "spec_types" => R::SpecTypes,
        "spec_objects" => R::SpecObjects,
        "spec_relations" => R::SpecRelations,
        "specifications" => R::Specifications,
        "relation_groups" => R::RelationGroups,
        "alternative_id" => R::AlternativeId,
        "spec_attributes" | "attributes" => R::SpecAttributes,
        "specified_values" => R::SpecifiedValues,
        "properties" => R::Properties,
        "values" => R::Values,
        "type" | "datatype" => R::Type,
        "definition" => R::Definition,
        "default_value" => R::DefaultValue,
        "source" => R::Source,
        "target" => R::Target,
        "source_specification" => R::SourceSpecification,
        "target_specification" => R::TargetSpecification,
        "children" | "hierarchy" => R::Children,
        "editable_attributes" => R::EditableAttributes,
        "object" => R::Object,
        "the_value" | "value" => R::TheValue,
        "original_value" => R::OriginalValue,
        _ => return None,
    })
}

const FAMILIES: &[(N, &str, N)] = &[
    (
        N::DatatypeDefinition,
        "boolean",
        N::DatatypeDefinitionBoolean,
    ),
    (N::DatatypeDefinition, "date", N::DatatypeDefinitionDate),
    (
        N::DatatypeDefinition,
        "integer",
        N::DatatypeDefinitionInteger,
    ),
    (N::DatatypeDefinition, "real", N::DatatypeDefinitionReal),
    (N::DatatypeDefinition, "string", N::DatatypeDefinitionString),
    (N::DatatypeDefinition, "xhtml", N::DatatypeDefinitionXhtml),
    (
        N::DatatypeDefinition,
        "enumeration",
        N::DatatypeDefinitionEnumeration,
    ),
    (N::SpecType, "spec_object_types", N::SpecObjectType),
    (N::SpecType, "spec_relation_types", N::SpecRelationType),
    (N::SpecType, "specification_types", N::SpecificationType),
    (N::SpecType, "relation_group_types", N::RelationGroupType),
    (N::AttributeValue, "boolean", N::AttributeValueBoolean),
    (N::AttributeValue, "date", N::AttributeValueDate),
    (N::AttributeValue, "integer", N::AttributeValueInteger),
    (N::AttributeValue, "real", N::AttributeValueReal),
    (N::AttributeValue, "string", N::AttributeValueString),
    (N::AttributeValue, "xhtml", N::AttributeValueXhtml),
    (
        N::AttributeValue,
        "enumeration",
        N::AttributeValueEnumeration,
    ),
];

pub(crate) fn family(base: N, name: &str) -> Option<N> {
    FAMILIES
        .iter()
        .find_map(|&(group, spelling, class)| (group == base && spelling == name).then_some(class))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discriminator_bases_are_abstract() {
        for &(base, _, _) in FAMILIES {
            assert!(base.is_abstract());
        }
    }

    #[test]
    fn discriminator_classes_are_concrete_subclasses() {
        for &(base, _, class) in FAMILIES {
            assert!(!class.is_abstract());
            assert!(class.is_a(base));
        }
    }

    #[test]
    fn discriminator_classes_fit_their_containment_slots() {
        for &(base, _, class) in FAMILIES {
            let (owner, role) = match base {
                N::DatatypeDefinition => (N::Content, R::Datatypes),
                N::SpecType => (N::Content, R::SpecTypes),
                N::AttributeValue => (N::SpecElementWithAttributes, R::Values),
                _ => panic!("unbound discriminator group"),
            };
            assert!(owner.contains(role, class.try_into().unwrap()));
        }
    }

    #[test]
    fn inferred_definition_containment_is_composite() {
        let attributes = N::SpecType
            .association(R::SpecAttributes)
            .expect("missing inferred definition containment");
        assert!(attributes.association_type.is_composite());
        assert!(N::AttributeDefinition.is_a(attributes.target));
    }
}
