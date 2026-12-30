use std::collections::HashMap;

use regex::Regex;
use reqif_core::{
    events::Value,
    model::kinds::ReqIfAttributeKind as Attr,
    store::{Node, NodeId, Store},
};

use crate::{
    Field, Literal,
    evaluate::{Expected, explicit_value},
    text::ResolvedField,
};

/// A condition used to select subjects or check related objects.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum Predicate {
    /// Test an explicit value on an object.
    Field {
        /// Value to examine.
        field: Field,
        /// Operation on the value.
        test: ValueTest,
        /// Report a missing field separately rather than silently returning false.
        report_missing: bool,
    },
    /// True when all child predicates match.
    All(Vec<Predicate>),
    /// True when at least one child predicate matches.
    Any(Vec<Predicate>),
    /// Negates the result of the child predicate.
    Not(Box<Predicate>),
    /// An unconditional boolean result.
    Constant(bool),
}

/// Comparison against a literal or text pattern.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum ValueTest {
    /// Native equality, as in [`crate::Check::Equals`].
    Equals(Literal),
    /// Native inequality; a missing field does not match.
    NotEquals(Literal),
    /// A literal, case-sensitive substring in a string field or identifier.
    Contains(String),
    /// A Rust regular expression on a string field, identifier, or decimal integer.
    Matches(String),
}

pub(super) enum ResolvedPredicate {
    Field {
        field: ResolvedField,
        test: ResolvedTest,
        report_missing: bool,
    },
    All(Vec<Self>),
    Any(Vec<Self>),
    Not(Box<Self>),
    Constant(bool),
}

pub(super) enum ResolvedTest {
    IdentifierEquals {
        text: String,
        negate: bool,
    },
    AttributeEquals {
        values: HashMap<NodeId, Expected>,
        negate: bool,
    },
    Contains(String),
    Matches(Regex),
}

impl ResolvedPredicate {
    pub(super) fn compile(store: &Store, predicate: &Predicate) -> Result<Self, String> {
        Ok(match predicate {
            Predicate::Field {
                field,
                test,
                report_missing,
            } => {
                let field = ResolvedField::compile(store, field)?;
                let test = ResolvedTest::compile(store, &field, test)?;
                Self::Field {
                    field,
                    test,
                    report_missing: *report_missing,
                }
            }
            Predicate::All(predicates) | Predicate::Any(predicates) => {
                if predicates.len() < 2 {
                    return Err("all and any predicates require at least two operands".into());
                }
                let clauses = predicates
                    .iter()
                    .map(|clause| Self::compile(store, clause))
                    .collect::<Result<_, _>>()?;
                if matches!(predicate, Predicate::All(_)) {
                    Self::All(clauses)
                } else {
                    Self::Any(clauses)
                }
            }
            Predicate::Not(predicate) => Self::Not(Box::new(Self::compile(store, predicate)?)),
            Predicate::Constant(value) => Self::Constant(*value),
        })
    }

    pub(super) fn matches(
        &self,
        store: &Store,
        object: &Node,
        missing: &mut impl FnMut(String),
    ) -> bool {
        match self {
            Self::Field {
                field,
                test,
                report_missing,
            } => match test.matches(store, object, field) {
                Some(matched) => matched,
                None => {
                    if *report_missing {
                        let name = field
                            .definition(object)
                            .and_then(|id| store.node(id))
                            .and_then(|definition| definition.string(Attr::Identifier));
                        let message = match name {
                            Some(name) => format!("attribute {name:?} is missing"),
                            None => {
                                "none of the configured attributes is present on this object".into()
                            }
                        };
                        missing(message);
                    }
                    false
                }
            },
            // Do not short-circuit: any branch may report a missing value.
            Self::All(predicates) => predicates.iter().fold(true, |result, predicate| {
                result & predicate.matches(store, object, missing)
            }),
            Self::Any(predicates) => predicates.iter().fold(false, |result, predicate| {
                result | predicate.matches(store, object, missing)
            }),
            Self::Not(predicate) => !predicate.matches(store, object, missing),
            Self::Constant(value) => *value,
        }
    }
}

impl ResolvedTest {
    fn compile(store: &Store, field: &ResolvedField, test: &ValueTest) -> Result<Self, String> {
        Ok(match test {
            ValueTest::Equals(value) | ValueTest::NotEquals(value) => {
                let negate = matches!(test, ValueTest::NotEquals(_));
                match field {
                    ResolvedField::Identifier => {
                        let Literal::Text(text) = value else {
                            return Err("identifier equality requires a string".into());
                        };
                        Self::IdentifierEquals {
                            text: text.clone(),
                            negate,
                        }
                    }
                    ResolvedField::Attributes(definitions) => {
                        let mut values = HashMap::new();
                        let mut definitions: Vec<_> = definitions
                            .values()
                            .filter_map(|id| store.node(*id).map(|node| (*id, node)))
                            .collect();
                        // Mixed-type lists must fail deterministically.
                        definitions.sort_unstable_by_key(|(_, node)| node.string(Attr::Identifier));
                        for (id, definition) in definitions {
                            values.insert(id, Expected::resolve(store, definition, value)?);
                        }
                        Self::AttributeEquals { values, negate }
                    }
                }
            }
            ValueTest::Contains(text) => {
                field.check_string_types(store)?;
                Self::Contains(text.clone())
            }
            ValueTest::Matches(pattern) => {
                field.check_text_types(store)?;
                Self::Matches(
                    Regex::new(pattern)
                        .map_err(|error| format!("invalid text pattern: {error}"))?,
                )
            }
        })
    }

    fn matches(&self, store: &Store, object: &Node, field: &ResolvedField) -> Option<bool> {
        match self {
            Self::IdentifierEquals { text, negate } => {
                Some((object.string(Attr::Identifier)? == text) != *negate)
            }
            Self::AttributeEquals { values, negate } => {
                let definition = field.definition(object)?;
                let value = explicit_value(store, object, definition)?;
                Some(values.get(&definition)?.matches(store, value) != *negate)
            }
            Self::Contains(substring) => match field {
                ResolvedField::Identifier => {
                    Some(object.string(Attr::Identifier)?.contains(substring))
                }
                ResolvedField::Attributes(_) => Some(
                    explicit_value(store, object, field.definition(object)?)?
                        .string(Attr::TheValue)?
                        .contains(substring),
                ),
            },
            Self::Matches(pattern) => match field {
                ResolvedField::Identifier => {
                    Some(pattern.is_match(object.string(Attr::Identifier)?))
                }
                ResolvedField::Attributes(_) => {
                    match explicit_value(store, object, field.definition(object)?)?
                        .attribute(Attr::TheValue)?
                    {
                        Value::String(value) => Some(pattern.is_match(value)),
                        Value::Integer(value) => Some(pattern.is_match(&value.to_string())),
                        _ => None,
                    }
                }
            },
        }
    }
}
