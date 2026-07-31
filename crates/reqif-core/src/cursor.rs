use crate::model::kinds::*;
use crate::model::nodes::ReqIfRoot;
use crate::model::schema::{NodeSpec, ReqIfAssociationType, ReqIfAttributeSpec};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaCursorError {
    InvalidAssociation {
        from: ReqIfNodeKind,
        to: ReqIfNodeKind,
    },
    CannotAscendFromRoot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LocationData {
    stack: Vec<NodeSpec>,
}

impl LocationData {
    fn last_node(&self) -> &NodeSpec {
        self.stack
            .last()
            .expect("Location stack should never be empty")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaCursor {
    data: LocationData,
}

impl SchemaCursor {
    pub fn new() -> Self {
        Self {
            data: LocationData {
                stack: vec![NodeSpec::of::<ReqIfRoot>()],
            },
        }
    }

    pub fn kind(&self) -> ReqIfNodeKind {
        self.data.last_node().kind
    }

    pub fn path(&self) -> Vec<ReqIfNodeKind> {
        self.data
            .stack
            .iter()
            .map(|node| node.kind)
            .collect::<Vec<_>>()
    }

    pub fn attributes(&self) -> &[ReqIfAttributeSpec] {
        self.data.last_node().attributes
    }

    pub fn supports_association(&self, node: ReqIfNodeKind) -> bool {
        self.data
            .last_node()
            .associations
            .iter()
            .any(|association| association.kind == node)
    }

    pub fn supports_attribute(&self, attr: ReqIfAttributeKind) -> bool {
        self.data
            .last_node()
            .attributes
            .iter()
            .any(|attribute| attribute.kind == attr)
    }

    pub fn descend_to(&mut self, target: ReqIfNodeKind) -> Result<(), SchemaCursorError> {
        match self
            .data
            .last_node()
            .associations
            .iter()
            .find(|association| {
                association.kind == target
                    && association.association_type == ReqIfAssociationType::Composite
            }) {
            Some(_) => {
                self.data.stack.push(target.into());
                Ok(())
            }
            None => Err(SchemaCursorError::InvalidAssociation {
                from: self.kind(),
                to: target,
            }),
        }
    }

    pub fn fork_and_descend_to(&self, target: ReqIfNodeKind) -> Result<Self, SchemaCursorError> {
        let mut new_location = self.clone();
        new_location.descend_to(target)?;
        Ok(new_location)
    }

    pub fn ascend(&mut self) -> Result<(), SchemaCursorError> {
        match self.data.last_node().kind {
            ReqIfNodeKind::Root => Err(SchemaCursorError::CannotAscendFromRoot),
            _ => {
                self.data.stack.pop();
                Ok(())
            }
        }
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

    #[test]
    fn test_location_initialization() {
        let cursor = SchemaCursor::default();
        assert_eq!(cursor.kind(), ReqIfNodeKind::Root);
        assert_eq!(cursor.path().len(), 1);
    }

    #[test]
    fn test_supports_attribute() {
        let cursor = SchemaCursor::new();
        assert!(cursor.supports_attribute(ReqIfAttributeKind::Lang));
        assert!(!cursor.supports_attribute(ReqIfAttributeKind::LongName));
    }

    #[test]
    fn test_supports_association() {
        let cursor = SchemaCursor::new();
        assert!(cursor.supports_association(ReqIfNodeKind::Header));
        assert!(!cursor.supports_association(ReqIfNodeKind::SpecObject));
    }

    #[test]
    fn test_descend_and_ascend() {
        let mut cursor = SchemaCursor::new();
        assert!(cursor.descend_to(ReqIfNodeKind::Header).is_ok());
        assert_eq!(cursor.kind(), ReqIfNodeKind::Header);
        assert!(cursor.ascend().is_ok());
        assert_eq!(cursor.kind(), ReqIfNodeKind::Root);
    }

    #[test]
    fn test_fork_and_descend_to() {
        let cursor = SchemaCursor::new();
        let new_cursor = cursor.fork_and_descend_to(ReqIfNodeKind::Header).unwrap();
        assert_eq!(new_cursor.kind(), ReqIfNodeKind::Header);
        assert_eq!(cursor.kind(), ReqIfNodeKind::Root); // Original cursor remains unchanged
    }
}
