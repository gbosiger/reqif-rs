use crate::model::defs::*;
use crate::model::nodes::ReqIfRoot;
use crate::model::spec::{ReqIfAssociationType, ReqIfAttributeSpec, ReqIfNodeSpec};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReqIfLocationError {
    InvalidAssociation {
        from: ReqIfNodeKind,
        to: ReqIfNodeKind,
    },
    CannotMoveBackFromRoot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ReqIfLocationData {
    stack: Vec<ReqIfNodeSpec>,
}

impl ReqIfLocationData {
    fn last_node(&self) -> &ReqIfNodeSpec {
        self.stack
            .last()
            .expect("Location stack should never be empty")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReqIfLocation {
    data: ReqIfLocationData,
}

impl ReqIfLocation {
    pub fn new() -> Self {
        Self {
            data: ReqIfLocationData {
                stack: vec![ReqIfNodeSpec::of::<ReqIfRoot>()],
            },
        }
    }

    pub fn kind(&self) -> ReqIfNodeKind {
        self.data.last_node().kind
    }

    pub fn current_path(&self) -> Vec<ReqIfNodeKind> {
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

    pub fn move_to(&mut self, target: ReqIfNodeKind) -> Result<(), ReqIfLocationError> {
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
            None => Err(ReqIfLocationError::InvalidAssociation {
                from: self.kind(),
                to: target,
            }),
        }
    }

    pub fn fork_and_move_to(&self, target: ReqIfNodeKind) -> Result<Self, ReqIfLocationError> {
        let mut new_location = self.clone();
        new_location.move_to(target)?;
        Ok(new_location)
    }

    pub fn back(&mut self) -> Result<(), ReqIfLocationError> {
        match self.data.last_node().kind {
            ReqIfNodeKind::Root => Err(ReqIfLocationError::CannotMoveBackFromRoot),
            _ => {
                self.data.stack.pop();
                Ok(())
            }
        }
    }
}

impl Default for ReqIfLocation {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_location_initialization() {
        let location = ReqIfLocation::default();
        assert_eq!(location.kind(), ReqIfNodeKind::Root);
        assert_eq!(location.current_path().len(), 1);
    }

    #[test]
    fn test_supports_attribute() {
        let location = ReqIfLocation::new();
        assert!(location.supports_attribute(ReqIfAttributeKind::Lang));
        assert!(!location.supports_attribute(ReqIfAttributeKind::LongName));
    }

    #[test]
    fn test_supports_association() {
        let location = ReqIfLocation::new();
        assert!(location.supports_association(ReqIfNodeKind::Header));
        assert!(!location.supports_association(ReqIfNodeKind::SpecObject));
    }

    #[test]
    fn test_move_to_and_back() {
        let mut location = ReqIfLocation::new();
        assert!(location.move_to(ReqIfNodeKind::Header).is_ok());
        assert_eq!(location.kind(), ReqIfNodeKind::Header);
        assert!(location.back().is_ok());
        assert_eq!(location.kind(), ReqIfNodeKind::Root);
    }

    #[test]
    fn fork_and_move_to() {
        let location = ReqIfLocation::new();
        let new_location = location.fork_and_move_to(ReqIfNodeKind::Header).unwrap();
        assert_eq!(new_location.kind(), ReqIfNodeKind::Header);
        assert_eq!(location.kind(), ReqIfNodeKind::Root); // Original location remains unchanged
    }
}
