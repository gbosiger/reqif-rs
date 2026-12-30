use serde::Deserialize;

use crate::{
    Check, ConfigurationError, Direction, ErrorKind, Field, Literal, Predicate, Rule, Severity,
    TextCheck, TextCondition, ValueTest,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    rule: Vec<RawRule>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRule {
    id: String,
    object_type: Option<String>,
    object_types: Option<Vec<String>>,
    severity: Option<RawSeverity>,
    message: Option<String>,
    when: Option<RawPredicate>,
    require: RawCheck,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum RawSeverity {
    Error,
    Warning,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCheck {
    attribute: Option<String>,
    equals: Option<toml::Value>,
    incoming: Option<String>,
    outgoing: Option<String>,
    related_types: Option<Vec<String>>,
    min: Option<u32>,
    max: Option<u32>,
    text: Option<RawText>,
    every: Option<RawEvery>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEvery {
    incoming: Option<String>,
    outgoing: Option<String>,
    predicate: RawPredicate,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum RawPredicate {
    Field(RawValuePredicate),
    All(Vec<RawPredicate>),
    Any(Vec<RawPredicate>),
    Not(Box<RawPredicate>),
    Constant(bool),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawValuePredicate {
    value: RawField,
    test: RawValueTest,
    #[serde(default)]
    report_missing: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum RawValueTest {
    Equals(toml::Value),
    NotEquals(toml::Value),
    Contains(String),
    Matches(String),
}

impl RawPredicate {
    fn into_predicate(self, rule: &str) -> Result<Predicate, ConfigurationError> {
        let parse_literal = |input| {
            literal(input).ok_or_else(|| {
                ConfigurationError::for_rule(
                    rule,
                    "comparison expects a string, boolean, number, or array of enumeration IDs",
                )
            })
        };
        let children = |group: Vec<Self>| {
            group
                .into_iter()
                .map(|child| child.into_predicate(rule))
                .collect::<Result<Vec<_>, _>>()
        };
        Ok(match self {
            Self::Field(raw) => Predicate::Field {
                field: raw.value.into(),
                test: match raw.test {
                    RawValueTest::Equals(value) => ValueTest::Equals(parse_literal(value)?),
                    RawValueTest::NotEquals(value) => ValueTest::NotEquals(parse_literal(value)?),
                    RawValueTest::Contains(value) => ValueTest::Contains(value),
                    RawValueTest::Matches(pattern) => ValueTest::Matches(pattern),
                },
                report_missing: raw.report_missing,
            },
            Self::All(group) => Predicate::All(children(group)?),
            Self::Any(group) => Predicate::Any(children(group)?),
            Self::Not(child) => Predicate::Not(Box::new(child.into_predicate(rule)?)),
            Self::Constant(value) => Predicate::Constant(value),
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum RawField {
    Identifier,
    Attribute(String),
    Attributes(Vec<String>),
}

impl From<RawField> for Field {
    fn from(field: RawField) -> Self {
        match field {
            RawField::Identifier => Self::Identifier,
            RawField::Attribute(id) => Self::Attributes(vec![id]),
            RawField::Attributes(ids) => Self::Attributes(ids),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawText {
    field: RawField,
    test: RawTextCondition,
    #[serde(default)]
    optional: bool,
    #[serde(default)]
    empty_as_missing: bool,
    #[serde(default)]
    zero_as_missing: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum RawTextCondition {
    Pattern(String),
    Parts(RawParts),
    ForbiddenWords(Vec<String>),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawParts {
    separator: String,
    count: u32,
}

impl From<RawText> for TextCheck {
    fn from(raw: RawText) -> Self {
        Self {
            field: raw.field.into(),
            condition: match raw.test {
                RawTextCondition::Pattern(pattern) => TextCondition::Pattern(pattern),
                RawTextCondition::Parts(parts) => TextCondition::Parts {
                    separator: parts.separator,
                    count: parts.count,
                },
                RawTextCondition::ForbiddenWords(words) => TextCondition::ForbiddenWords(words),
            },
            optional: raw.optional,
            empty_as_missing: raw.empty_as_missing,
            zero_as_missing: raw.zero_as_missing,
        }
    }
}

/// Parses the TOML policy format into rules that can also be constructed in Rust.
///
/// # Errors
///
/// Returns an error for malformed TOML, unknown fields, or incompatible check
/// options. Use [`crate::evaluate`] to resolve types, attributes, and literals
/// against a particular document.
pub fn parse_toml(input: &str) -> Result<Vec<Rule>, ConfigurationError> {
    let file: File = toml::from_str(input)
        .map_err(|error| ConfigurationError(ErrorKind::Toml(Box::new(error))))?;
    file.rule.into_iter().map(RawRule::into_rule).collect()
}

impl RawRule {
    fn into_rule(self) -> Result<Rule, ConfigurationError> {
        let RawCheck {
            attribute,
            equals,
            incoming,
            outgoing,
            related_types,
            min,
            max,
            text,
            every,
        } = self.require;
        let count_options = related_types.is_some() || min.is_some() || max.is_some();
        let check = match (attribute, equals, incoming, outgoing, text, every) {
            (Some(attribute), value, None, None, None, None) if !count_options => match value {
                Some(value) => Check::Equals {
                    attribute,
                    value: literal(value).ok_or_else(|| {
                        ConfigurationError::for_rule(
                            &self.id,
                            "equals expects a string, boolean, number, or array of enumeration IDs",
                        )
                    })?,
                },
                None => Check::Present { attribute },
            },
            (None, None, Some(relation_type), None, None, None) => Check::RelatedCount {
                direction: Direction::Incoming,
                relation_type,
                related_types: related_types.unwrap_or_default(),
                min,
                max,
            },
            (None, None, None, Some(relation_type), None, None) => Check::RelatedCount {
                direction: Direction::Outgoing,
                relation_type,
                related_types: related_types.unwrap_or_default(),
                min,
                max,
            },
            (None, None, None, None, Some(text), None) if !count_options => {
                Check::Text(text.into())
            }
            (None, None, None, None, None, Some(every)) if !count_options => {
                let (direction, relation_type) = match (every.incoming, every.outgoing) {
                    (Some(relation_type), None) => (Direction::Incoming, relation_type),
                    (None, Some(relation_type)) => (Direction::Outgoing, relation_type),
                    _ => {
                        return Err(ConfigurationError::for_rule(
                            &self.id,
                            "every requires one incoming or outgoing relation type",
                        ));
                    }
                };
                Check::EveryRelated {
                    direction,
                    relation_type,
                    predicate: every.predicate.into_predicate(&self.id)?,
                }
            }
            _ => {
                return Err(ConfigurationError::for_rule(
                    &self.id,
                    "require one attribute, text, incoming, outgoing or every check",
                ));
            }
        };
        let mut selectors = match (self.object_type, self.object_types) {
            (Some(name), None) => vec![name],
            (None, Some(names)) if !names.is_empty() => names,
            _ => {
                return Err(ConfigurationError::for_rule(
                    &self.id,
                    "use object_type or a nonempty object_types list",
                ));
            }
        }
        .into_iter();
        let when = self
            .when
            .map(|predicate| predicate.into_predicate(&self.id))
            .transpose()?;
        Ok(Rule {
            id: self.id,
            object_type: selectors.next().expect("a rule selects at least one type"),
            additional_object_types: selectors.collect(),
            check,
            when,
            severity: match self.severity {
                Some(RawSeverity::Warning) => Severity::Warning,
                Some(RawSeverity::Error) | None => Severity::Error,
            },
            message: self.message,
        })
    }
}

fn literal(value: toml::Value) -> Option<Literal> {
    Some(match value {
        toml::Value::String(value) => Literal::Text(value),
        toml::Value::Boolean(value) => Literal::Boolean(value),
        toml::Value::Integer(value) => Literal::Integer(value),
        toml::Value::Float(value) => Literal::Real(value),
        toml::Value::Array(values) => Literal::Enumeration(
            values
                .into_iter()
                .map(|value| match value {
                    toml::Value::String(value) => Some(value),
                    _ => None,
                })
                .collect::<Option<_>>()?,
        ),
        _ => return None,
    })
}
