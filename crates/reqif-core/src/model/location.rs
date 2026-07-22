use crate::model::{ReqIfAttributeKind, ReqIfNodeKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReqIfLocationData {
    stack: Vec<ReqIfNodeKind>,
    current_attr: Option<ReqIfAttributeKind>,
}

impl ReqIfLocationData {
    pub(crate) fn new_root() -> Self {
        Self {
            stack: vec![ReqIfNodeKind::Root],
            current_attr: None,
        }
    }
}
