use crate::model::kinds::*;
use crate::model::schema::{NodeSpecDefinition, ReqIfAttributeSpec, SchemaEdge};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaCursorError {
    InvalidAssociation {
        from: ReqIfNodeKind,
        role: ReqIfAssociationRole,
        to: ReqIfNodeKind,
    },
    CannotAscendFromRoot,
}

/// The incoming role distinguishes paths with the same target class, such as
/// XHTML's value and original value. Only the root has no incoming role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchemaLocation {
    pub kind: ReqIfNodeKind,
    pub role: Option<ReqIfAssociationRole>,
}

/// Traverses concrete classes along containment roles. This checks schema
/// structure, not document occurrence counts, identities, or reference values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaCursor {
    stack: Vec<SchemaLocation>,
}

impl SchemaCursor {
    pub fn new() -> Self {
        Self {
            stack: vec![SchemaLocation {
                kind: ReqIfNodeKind::Root,
                role: None,
            }],
        }
    }

    pub fn kind(&self) -> ReqIfNodeKind {
        self.stack
            .last()
            .expect("cursor always contains the root")
            .kind
    }

    pub fn path(&self) -> &[SchemaLocation] {
        &self.stack
    }

    pub fn attributes(&self) -> impl Iterator<Item = ReqIfAttributeSpec> {
        self.kind().attributes()
    }

    /// Includes both containment and reference associations.
    pub fn supports_association(&self, role: ReqIfAssociationRole, target: ReqIfNodeKind) -> bool {
        self.kind().accepts(role, target)
    }

    pub fn supports_attribute(&self, attr: ReqIfAttributeKind) -> bool {
        self.kind().attribute(attr).is_some()
    }

    pub fn descend_to(
        &mut self,
        role: ReqIfAssociationRole,
        target: ReqIfNodeKind,
    ) -> Result<(), SchemaCursorError> {
        if !self.kind().contains(role, target) {
            return Err(SchemaCursorError::InvalidAssociation {
                from: self.kind(),
                role,
                to: target,
            });
        }
        self.stack.push(SchemaLocation {
            kind: target,
            role: Some(role),
        });
        Ok(())
    }

    /// Use a const-checked edge while still checking the dynamic cursor position
    /// and rejecting references (which are not containment steps).
    pub fn descend<From: NodeSpecDefinition, To: NodeSpecDefinition>(
        &mut self,
        edge: SchemaEdge<From, To>,
    ) -> Result<(), SchemaCursorError> {
        if self.kind() != From::KIND {
            return Err(SchemaCursorError::InvalidAssociation {
                from: self.kind(),
                role: edge.spec().role,
                to: To::KIND,
            });
        }
        self.descend_to(edge.spec().role, To::KIND)
    }

    pub fn fork_and_descend_to(
        &self,
        role: ReqIfAssociationRole,
        target: ReqIfNodeKind,
    ) -> Result<Self, SchemaCursorError> {
        let mut cursor = self.clone();
        cursor.descend_to(role, target)?;
        Ok(cursor)
    }

    pub fn ascend(&mut self) -> Result<(), SchemaCursorError> {
        if self.stack.len() == 1 {
            return Err(SchemaCursorError::CannotAscendFromRoot);
        }
        self.stack.pop();
        Ok(())
    }
}

impl Default for SchemaCursor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::nodes::*;
    use ReqIfAssociationRole as R;
    use ReqIfNodeKind as N;

    #[test]
    fn root_and_fork() {
        let mut cursor = SchemaCursor::new();
        assert_eq!(cursor.kind(), N::Root);
        assert_eq!(
            cursor.path(),
            &[SchemaLocation {
                kind: N::Root,
                role: None
            }]
        );
        assert!(cursor.supports_attribute(ReqIfAttributeKind::Lang));
        assert!(!cursor.supports_attribute(ReqIfAttributeKind::LongName));
        assert!(cursor.supports_association(R::Header, N::Header));
        assert_eq!(
            cursor.ascend(),
            Err(SchemaCursorError::CannotAscendFromRoot)
        );
        let fork = cursor.fork_and_descend_to(R::Header, N::Header).unwrap();
        assert_eq!(fork.kind(), N::Header);
        assert_eq!(cursor.kind(), N::Root);
    }

    #[test]
    fn concrete_datatype_in_abstract_slot() {
        const CONTENT: SchemaEdge<ReqIfRoot, ReqIfContent> = SchemaEdge::new(R::Content);
        const STRING: SchemaEdge<ReqIfContent, ReqIfDatatypeDefinitionString> =
            SchemaEdge::new(R::Datatypes);
        let mut cursor = SchemaCursor::new();
        assert!(cursor.descend(STRING).is_err());
        cursor.descend(CONTENT).unwrap();
        cursor.descend(STRING).unwrap();
        assert!(cursor.supports_attribute(ReqIfAttributeKind::Identifier));
        assert!(cursor.supports_attribute(ReqIfAttributeKind::MaxLength));
        assert_eq!(cursor.attributes().count(), 5);
        cursor.ascend().unwrap();
        assert_eq!(cursor.kind(), N::Content);
    }

    #[test]
    fn invalid_steps_do_not_change_position() {
        let mut cursor = SchemaCursor::new();
        cursor.descend_to(R::Content, N::Content).unwrap();
        let before = cursor.clone();
        assert!(
            cursor
                .descend_to(R::Datatypes, N::DatatypeDefinition)
                .is_err()
        );
        assert!(cursor.descend_to(R::Datatypes, N::SpecObject).is_err());
        assert!(cursor.descend_to(R::Header, N::Header).is_err());
        assert_eq!(cursor, before);
        cursor.descend_to(R::SpecObjects, N::SpecObject).unwrap();
        let before = cursor.clone();
        assert!(cursor.supports_association(R::Type, N::SpecObjectType));
        assert!(cursor.descend_to(R::Type, N::SpecObjectType).is_err());
        assert_eq!(cursor, before);
    }

    #[test]
    fn xhtml_roles_survive_in_paths() {
        let mut cursor = SchemaCursor::new();
        cursor.descend_to(R::Content, N::Content).unwrap();
        cursor.descend_to(R::SpecObjects, N::SpecObject).unwrap();
        cursor
            .descend_to(R::Values, N::AttributeValueXhtml)
            .unwrap();
        let value = cursor
            .fork_and_descend_to(R::TheValue, N::XhtmlContent)
            .unwrap();
        let original = cursor
            .fork_and_descend_to(R::OriginalValue, N::XhtmlContent)
            .unwrap();
        assert_eq!(value.kind(), original.kind());
        assert_ne!(value.path(), original.path());
    }

    #[test]
    fn default_value_needs_no_element_owner() {
        let mut cursor = SchemaCursor::new();
        for (role, kind) in [
            (R::Content, N::Content),
            (R::SpecTypes, N::SpecObjectType),
            (R::SpecAttributes, N::AttributeDefinitionEnumeration),
            (R::DefaultValue, N::AttributeValueEnumeration),
        ] {
            cursor.descend_to(role, kind).unwrap();
        }
        assert_eq!(cursor.kind(), N::AttributeValueEnumeration);
        assert!(
            cursor
                .kind()
                .associations()
                .all(|a| a.target != N::SpecElementWithAttributes)
        );
    }
}
