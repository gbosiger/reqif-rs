use serde::Deserialize;

use crate::{
    Check, ConfigurationError, Direction, ErrorKind, Field, Literal, Rule, Severity, TextCheck,
    TextCondition,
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
        } = self.require;
        let count_options = related_types.is_some() || min.is_some() || max.is_some();
        let check = match (attribute, equals, incoming, outgoing, text) {
            (Some(attribute), value, None, None, None) if !count_options => match value {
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
            (None, None, Some(relation_type), None, None) => Check::RelatedCount {
                direction: Direction::Incoming,
                relation_type,
                related_types: related_types.unwrap_or_default(),
                min,
                max,
            },
            (None, None, None, Some(relation_type), None) => Check::RelatedCount {
                direction: Direction::Outgoing,
                relation_type,
                related_types: related_types.unwrap_or_default(),
                min,
                max,
            },
            (None, None, None, None, Some(text)) if !count_options => Check::Text(text.into()),
            _ => {
                return Err(ConfigurationError::for_rule(
                    &self.id,
                    "require one attribute, text, incoming or outgoing check",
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
        Ok(Rule {
            id: self.id,
            object_type: selectors.next().expect("a rule selects at least one type"),
            additional_object_types: selectors.collect(),
            check,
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
