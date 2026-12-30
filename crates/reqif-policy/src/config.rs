use serde::Deserialize;

use crate::{Check, ConfigurationError, Direction, ErrorKind, Literal, Rule, Severity};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    rule: Vec<RawRule>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRule {
    id: String,
    object_type: String,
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
        } = self.require;
        let check = match (attribute, equals, incoming, outgoing) {
            (Some(attribute), value, None, None) if related_types.is_none() && min.is_none() && max.is_none() => {
                match value {
                    Some(value) => Check::Equals {
                        attribute,
                        value: literal(value).ok_or_else(|| ConfigurationError::for_rule(
                            &self.id, "equals expects a string, boolean, number, or array of enumeration IDs",
                        ))?,
                    },
                    None => Check::Present { attribute },
                }
            }
            (None, None, Some(relation_type), None) => Check::RelatedCount {
                direction: Direction::Incoming, relation_type, related_types: related_types.unwrap_or_default(), min, max,
            },
            (None, None, None, Some(relation_type)) => Check::RelatedCount {
                direction: Direction::Outgoing, relation_type, related_types: related_types.unwrap_or_default(), min, max,
            },
            _ => return Err(ConfigurationError::for_rule(
                &self.id, "require either attribute (optionally with equals), incoming, or outgoing",
            )),
        };
        Ok(Rule {
            id: self.id,
            object_type: self.object_type,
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
