//! Project-defined declarative policy checks over a joined ReqIF store.

mod config;
mod evaluate;
mod predicate;
mod text;

use std::{error::Error, fmt};

use reqif_core::store::Location;

pub use config::parse_toml;
pub use evaluate::evaluate;
pub use predicate::{Predicate, ValueTest};
pub use text::{Field, TextCheck, TextCondition};

/// Whether a diagnostic blocks validation or is informational.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Severity {
    /// Blocks validation.
    #[default]
    Error,
    /// Reports evidence without blocking validation.
    Warning,
}

/// Which endpoint of a relation is the rule's subject.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    /// The subject is the relation's target.
    Incoming,
    /// The subject is the relation's source.
    Outgoing,
}

/// An equality operand interpreted against the attribute's resolved definition.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum Literal {
    /// Literal string, or RFC 3339/XHTML text for the corresponding definition.
    Text(String),
    /// Native boolean.
    Boolean(bool),
    /// Native integer; accepted also for real definitions.
    Integer(i64),
    /// Finite floating-point value.
    Real(f64),
    /// Selection of enumeration literal identifiers.
    Enumeration(Vec<String>),
}

/// The condition subject objects must satisfy.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum Check {
    /// Require an explicit value, without applying the model default.
    Present {
        /// Attribute definition ID owned by the selected object type.
        attribute: String,
    },
    /// Require an explicit native value equal to the operand.
    Equals {
        /// Attribute definition ID owned by the selected object type.
        attribute: String,
        /// Expected native value.
        value: Literal,
    },
    /// Count distinct eligible objects linked by a specified relation type.
    RelatedCount {
        /// Direction relative to the selected object.
        direction: Direction,
        /// Exact relation type identifier.
        relation_type: String,
        /// Eligible object type identifiers; empty means any type.
        related_types: Vec<String>,
        /// Inclusive lower bound, if specified.
        min: Option<u32>,
        /// Inclusive upper bound, if specified.
        max: Option<u32>,
    },
    /// Validate the text of an explicit field or the object's identifier.
    Text(TextCheck),
    /// Require every related object to satisfy a predicate.
    EveryRelated {
        /// Direction relative to the selected object.
        direction: Direction,
        /// Exact relation type identifier.
        relation_type: String,
        /// Test on each endpoint of that relation type.
        predicate: Predicate,
    },
}

/// Selects one or more exact SpecObject types and applies one check.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    /// Nonempty diagnostic identifier, unique within a rule set.
    pub id: String,
    /// Exact SpecObjectType identifier.
    pub object_type: String,
    /// Additional exact SpecObjectType identifiers selected by the same rule.
    pub additional_object_types: Vec<String>,
    /// The condition checked on each matching SpecObject.
    pub check: Check,
    /// Optional predicate that selects subjects before running the check.
    pub when: Option<Predicate>,
    /// The diagnostic severity.
    pub severity: Severity,
    /// Overrides the default check message, or adds context to an endpoint failure.
    pub message: Option<String>,
}

impl Rule {
    /// Creates an error-level rule with the default diagnostic message.
    pub fn new(id: impl Into<String>, object_type: impl Into<String>, check: Check) -> Self {
        Self {
            id: id.into(),
            object_type: object_type.into(),
            additional_object_types: Vec::new(),
            check,
            when: None,
            severity: Severity::Error,
            message: None,
        }
    }
}

/// A violation and its original subject and evidence locations.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    /// The rule's diagnostic severity.
    pub severity: Severity,
    /// The rule identifier.
    pub rule: String,
    /// The violating object identifier.
    pub subject: String,
    /// The diagnostic text.
    pub message: String,
    /// The subject's location in the original input.
    pub location: Location,
    /// Evidence locations of eligible objects for a count violation or the failed endpoint.
    pub related: Vec<Location>,
}

/// Invalid rule syntax or a rule that does not resolve against the document.
#[derive(Debug)]
pub struct ConfigurationError(ErrorKind);

#[derive(Debug)]
enum ErrorKind {
    Toml(Box<toml::de::Error>),
    Rule { id: String, message: String },
}

impl ConfigurationError {
    fn for_rule(id: &str, message: impl Into<String>) -> Self {
        Self(ErrorKind::Rule {
            id: id.to_owned(),
            message: message.into(),
        })
    }
}

impl fmt::Display for ConfigurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            ErrorKind::Toml(error) => fmt::Display::fmt(error, f),
            ErrorKind::Rule { id, message } => write!(f, "rule {id:?}: {message}"),
        }
    }
}

impl Error for ConfigurationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.0 {
            ErrorKind::Toml(error) => Some(error.as_ref()),
            ErrorKind::Rule { .. } => None,
        }
    }
}
