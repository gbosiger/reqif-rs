use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
};

use regex::Regex;
use reqif_core::{
    events::Value,
    model::kinds::{
        ReqIfAssociationKind as Role, ReqIfAttributeKind as Attr, ReqIfNodeKind as Kind,
    },
    store::{Node, NodeId, Store},
};

use crate::evaluate::explicit_value;

/// A value on the current subject or related object.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Field {
    /// The object's ReqIF identifier.
    Identifier,
    /// Attribute definitions, with at most one on any given object type.
    Attributes(Vec<String>),
}

/// A reusable text or identifier condition.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextCondition {
    /// Match a Rust regular expression. Add anchors to constrain where it matches.
    Pattern(String),
    /// Require exactly this many non-overlapping delimiter-separated parts.
    Parts {
        /// Explicit separator; empty separators are invalid.
        separator: String,
        /// Expected part count, including empty parts.
        count: u32,
    },
    /// Forbid whitespace-delimited tokens, ignoring surrounding ASCII punctuation and case.
    ForbiddenWords(Vec<String>),
}

/// Applies a text condition to a string, identifier, or decimal integer.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextCheck {
    /// Object value to examine.
    pub field: Field,
    /// Condition on present values.
    pub condition: TextCondition,
    /// Ignore a missing value instead of reporting a violation.
    pub optional: bool,
    /// Treat the empty string as missing.
    pub empty_as_missing: bool,
    /// Treat the integer zero as missing.
    pub zero_as_missing: bool,
}

impl TextCheck {
    /// Creates a required condition without treating explicit values as missing.
    pub fn new(field: Field, condition: TextCondition) -> Self {
        Self {
            field,
            condition,
            optional: false,
            empty_as_missing: false,
            zero_as_missing: false,
        }
    }
}

pub(super) enum ResolvedField {
    Identifier,
    Attributes(HashMap<NodeId, NodeId>),
}

impl ResolvedField {
    pub(super) fn compile(store: &Store, field: &Field) -> Result<Self, String> {
        let Field::Attributes(ids) = field else {
            return Ok(Self::Identifier);
        };
        if ids.is_empty() {
            return Err("attribute list must not be empty".into());
        }
        let mut definitions = HashMap::new();
        for id in ids {
            let pair = store
                .find(id)
                .and_then(|definition| {
                    let owner = store.node(definition)?.parent()?;
                    let node = store.node(owner)?;
                    (node.kind() == Kind::SpecObjectType
                        && node.children().iter().any(|child| {
                            child.role == Role::SpecAttributes && child.node == definition
                        }))
                    .then_some((owner, definition))
                })
                .ok_or_else(|| {
                    format!("{id:?} is not an attribute definition owned by an object type")
                })?;
            if definitions.insert(pair.0, pair.1).is_some() {
                return Err("field lists more than one attribute for the same object type".into());
            }
        }
        Ok(Self::Attributes(definitions))
    }

    pub(super) fn definition(&self, object: &Node) -> Option<NodeId> {
        match self {
            Self::Identifier => None,
            Self::Attributes(definitions) => {
                definitions.get(&object.reference(Role::Type)?).copied()
            }
        }
    }

    pub(super) fn check_text_types(&self, store: &Store) -> Result<(), String> {
        if let Self::Attributes(definitions) = self {
            for definition in definitions.values().filter_map(|id| store.node(*id)) {
                if !matches!(
                    definition.kind(),
                    Kind::AttributeDefinitionString | Kind::AttributeDefinitionInteger
                ) {
                    return Err("text predicates require string or integer definitions".into());
                }
            }
        }
        Ok(())
    }

    pub(super) fn check_string_types(&self, store: &Store) -> Result<(), String> {
        if let Self::Attributes(definitions) = self
            && definitions
                .values()
                .filter_map(|id| store.node(*id))
                .any(|definition| definition.kind() != Kind::AttributeDefinitionString)
        {
            return Err("substring predicates require string definitions".into());
        }
        Ok(())
    }
}

pub(super) struct ResolvedTextCheck {
    field: ResolvedField,
    condition: Matcher,
    optional: bool,
    empty_as_missing: bool,
    zero_as_missing: bool,
}

enum Matcher {
    Pattern(Regex),
    Parts { separator: String, count: u32 },
    ForbiddenWords(HashSet<String>),
}

impl ResolvedTextCheck {
    pub(super) fn compile(
        store: &Store,
        check: &TextCheck,
        object_type: NodeId,
    ) -> Result<Self, String> {
        let field = ResolvedField::compile(store, &check.field)?;
        field.check_text_types(store)?;
        if let ResolvedField::Attributes(definitions) = &field
            && !definitions.contains_key(&object_type)
        {
            return Err("text check needs an attribute owned by each selected object type".into());
        }
        let condition = match &check.condition {
            TextCondition::Pattern(pattern) => Matcher::Pattern(
                Regex::new(pattern).map_err(|error| format!("invalid text pattern: {error}"))?,
            ),
            TextCondition::Parts { separator, count } => {
                if separator.is_empty() || *count == 0 {
                    return Err("part count and separator must be nonempty".into());
                }
                Matcher::Parts {
                    separator: separator.clone(),
                    count: *count,
                }
            }
            TextCondition::ForbiddenWords(words) => {
                if words.is_empty()
                    || words
                        .iter()
                        .any(|word| word.is_empty() || word.chars().any(word_separator))
                {
                    return Err("forbidden_words must contain nonempty words without spaces".into());
                }
                Matcher::ForbiddenWords(words.iter().map(|word| word.to_lowercase()).collect())
            }
        };
        Ok(Self {
            field,
            condition,
            optional: check.optional,
            empty_as_missing: check.empty_as_missing,
            zero_as_missing: check.zero_as_missing,
        })
    }

    pub(super) fn violations(&self, store: &Store, object: &Node) -> Vec<String> {
        let value = match &self.field {
            ResolvedField::Identifier => object.string(Attr::Identifier).map(Cow::Borrowed),
            ResolvedField::Attributes(_) => self
                .field
                .definition(object)
                .and_then(|id| explicit_value(store, object, id))
                .and_then(|value| match value.attribute(Attr::TheValue)? {
                    Value::String(text) if !self.empty_as_missing || !text.is_empty() => {
                        Some(Cow::Borrowed(text.as_ref()))
                    }
                    Value::Integer(value) if !self.zero_as_missing || *value != 0 => {
                        Some(Cow::Owned(value.to_string()))
                    }
                    _ => None,
                }),
        };
        let Some(value) = value else {
            return if self.optional {
                Vec::new()
            } else {
                vec!["a text value is required".into()]
            };
        };
        match &self.condition {
            Matcher::Pattern(pattern) if !pattern.is_match(&value) => vec![format!(
                "value {value:?} does not match {:?}",
                pattern.as_str()
            )],
            Matcher::Parts { separator, count }
                if value.split(separator.as_str()).count() != *count as usize =>
            {
                vec![format!("expected {count} parts separated by {separator:?}")]
            }
            Matcher::ForbiddenWords(words) => value
                .split(word_separator)
                .map(|word| {
                    word.trim_matches(|c: char| c.is_ascii_punctuation())
                        .to_lowercase()
                })
                .filter(|word| words.contains(word))
                .map(|word| format!("contains forbidden word {word:?}"))
                .collect(),
            _ => Vec::new(),
        }
    }
}

fn word_separator(character: char) -> bool {
    character.is_whitespace() || matches!(character, '\u{1c}'..='\u{1f}')
}
