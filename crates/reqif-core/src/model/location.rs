use crate::model::defs::ReqIfAttributeKind;
use crate::model::defs::ReqIfNodeKind;
use crate::model::spec::ReqIfNodeSpec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReqIfLocationData {
    stack: Vec<ReqIfNodeSpec>,
    current_attr: Option<ReqIfAttributeKind>,
}

impl ReqIfLocationData {
    pub(crate) fn new_root() -> Self {
        Self {
            stack: vec![ReqIfNodeKind::Root],
            current_attr: None,
        }
    }

    pub(crate) fn kind(&self) -> ReqIfNodeKind {
        *self.stack.last().expect("Stack is empty")
    }

    pub(crate) fn current_path(&self) -> &[ReqIfNodeKind] {
        &self.stack
    }

    pub(crate) fn current_attribute(&self) -> Option<ReqIfAttributeKind> {
        self.current_attr
    }

    pub(crate) fn clear_attribute(&mut self) {
        self.current_attr = None;
    }

    pub(crate) fn set_attribute(&mut self, attribute: ReqIfAttributeKind) {
        self.current_attr = Some(attribute);
    }

    pub(crate) fn push(&mut self, target: ReqIfNodeKind) {
        self.stack.push(target);
    }

    pub(crate) fn pop(&mut self) -> Option<ReqIfNodeKind> {
        self.stack.pop()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReqIfLocation {
    data: ReqIfLocationData,
}

impl ReqIfLocation {
    pub fn new() -> Self {
        Self {
            data: ReqIfLocationData::new_root(),
        }
    }

    pub fn kind(&self) -> ReqIfNodeKind {
        self.data.kind()
    }

    pub fn current_path(&self) -> &[ReqIfNodeKind] {
        self.data.current_path()
    }

    pub fn current_attribute(&self) -> Option<ReqIfAttributeKind> {
        self.data.current_attribute()
    }
}
