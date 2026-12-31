use std::collections::{HashMap, HashSet};

use reqif_core::{
    events::Value,
    model::kinds::{
        ReqIfAssociationKind as Role, ReqIfAttributeKind as Attr, ReqIfNodeKind as Kind,
        ReqIfPayloadKind as Payload,
    },
    store::{Location, Node, NodeId, Store, normalize_xhtml},
};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::{
    Check, ConfigurationError, Direction, Literal, Rule, Violation, predicate::ResolvedPredicate,
    text::ResolvedTextCheck,
};

struct Compiled<'a> {
    rule: &'a Rule,
    object_type: NodeId,
    check: ResolvedCheck,
    when: Option<ResolvedPredicate>,
}

enum ResolvedCheck {
    Attribute {
        definition: NodeId,
        equals: Option<Expected>,
    },
    RelatedCount {
        direction: Direction,
        relation_type: NodeId,
        eligible: HashSet<NodeId>,
        min: Option<u32>,
        max: Option<u32>,
    },
    Text(ResolvedTextCheck),
    EveryRelated {
        direction: Direction,
        relation_type: NodeId,
        predicate: ResolvedPredicate,
    },
}

pub(super) enum Expected {
    Scalar(Value<'static>),
    Date(OffsetDateTime),
    Xhtml(String),
    Enumeration(HashSet<NodeId>),
}

/// Evaluates rules in rule order, then selected type and store order.
///
/// Only explicit values count. Link checks filter by the specified direction
/// and type and count distinct eligible endpoint objects.
///
/// # Errors
///
/// Returns invalid configuration without evaluating any rules. This includes
/// unknown or wrong-kind identifiers, an attribute outside the selected type,
/// an incompatible literal, or missing or inconsistent count bounds.
pub fn evaluate(store: &Store, rules: &[Rule]) -> Result<Vec<Violation>, ConfigurationError> {
    let mut ids = HashSet::new();
    let mut compiled = Vec::with_capacity(rules.len());
    for rule in rules {
        if rule.id.trim().is_empty() || !ids.insert(rule.id.as_str()) {
            return Err(ConfigurationError::for_rule(
                &rule.id,
                "rule ID is empty or duplicated",
            ));
        }
        let mut types = HashSet::new();
        for object_type in std::iter::once(&rule.object_type).chain(&rule.additional_object_types) {
            if !types.insert(object_type) {
                return Err(ConfigurationError::for_rule(
                    &rule.id,
                    format!("duplicate object type {object_type:?}"),
                ));
            }
            compiled.push(compile(store, rule, object_type)?);
        }
    }

    let selected: HashSet<_> = compiled.iter().map(|rule| rule.object_type).collect();
    let mut objects: HashMap<_, Vec<_>> = HashMap::new();
    for (id, object) in store.of_kind(Kind::SpecObject) {
        if let Some(kind) = object
            .reference(Role::Type)
            .filter(|kind| selected.contains(kind))
        {
            objects.entry(kind).or_default().push((id, object));
        }
    }
    let links = relevant_links(store, &compiled);
    let mut violations = Vec::new();
    for compiled in compiled {
        let Some(subjects) = objects.get(&compiled.object_type) else {
            continue;
        };
        for &(id, object) in subjects {
            if let Some(predicate) = &compiled.when
                && !predicate.matches(store, object, &mut |message| {
                    violations.push(record(compiled.rule, object, message, Vec::new()));
                })
            {
                continue;
            }
            let (default_message, related) = match &compiled.check {
                ResolvedCheck::Attribute { definition, equals } => {
                    let value = explicit_value(store, object, *definition);
                    if value.is_some_and(|value| {
                        equals
                            .as_ref()
                            .is_none_or(|expected| expected.matches(store, value))
                    }) {
                        continue;
                    }
                    let (Check::Present { attribute } | Check::Equals { attribute, .. }) =
                        &compiled.rule.check
                    else {
                        unreachable!("a resolved attribute check comes from an attribute rule")
                    };
                    let message = if value.is_none() {
                        format!("attribute {attribute:?} requires an explicit value")
                    } else {
                        format!("attribute {attribute:?} does not equal the configured value")
                    };
                    (message, Vec::new())
                }
                ResolvedCheck::RelatedCount {
                    direction,
                    relation_type,
                    eligible,
                    min,
                    max,
                } => {
                    let endpoints = links
                        .get(&(*direction, *relation_type, id))
                        .into_iter()
                        .flatten()
                        .filter(|link| link.first);
                    let matches = endpoints
                        .filter_map(|link| store.node(link.endpoint))
                        .filter(|object| {
                            eligible.is_empty()
                                || object
                                    .reference(Role::Type)
                                    .is_some_and(|kind| eligible.contains(&kind))
                        });
                    let count = matches.clone().count();
                    if min.is_none_or(|min| count >= min as usize)
                        && max.is_none_or(|max| count <= max as usize)
                    {
                        continue;
                    }
                    let bounds = match (min, max) {
                        (Some(min), Some(max)) if min == max => format!("exactly {min}"),
                        (Some(min), Some(max)) => format!("between {min} and {max}"),
                        (Some(min), None) => format!("at least {min}"),
                        (None, Some(max)) => format!("at most {max}"),
                        (None, None) => unreachable!("count checks require at least one bound"),
                    };
                    (
                        format!(
                            "expected {bounds} distinct eligible related objects; found {count}"
                        ),
                        matches.map(|object| object.location().clone()).collect(),
                    )
                }
                ResolvedCheck::Text(check) => {
                    violations.extend(
                        check
                            .violations(store, object)
                            .into_iter()
                            .map(|message| violation(compiled.rule, object, message, Vec::new())),
                    );
                    continue;
                }
                ResolvedCheck::EveryRelated {
                    direction,
                    relation_type,
                    predicate,
                } => {
                    for link in links
                        .get(&(*direction, *relation_type, id))
                        .into_iter()
                        .flatten()
                    {
                        let endpoint = store
                            .node(link.endpoint)
                            .expect("a validated link has an endpoint");
                        if predicate.matches(store, endpoint, &mut |message| {
                            violations.push(record(compiled.rule, endpoint, message, Vec::new()));
                        }) {
                            continue;
                        }
                        let target = endpoint
                            .string(Attr::Identifier)
                            .expect("an endpoint has an ID");
                        let relation = store
                            .node(link.relation)
                            .and_then(|node| node.string(Attr::Identifier))
                            .expect("a validated link has an ID");
                        let mut message = format!(
                            "related object {target:?} on relation {relation:?} failed its predicate"
                        );
                        if let Some(explanation) = &compiled.rule.message {
                            message.push_str(": ");
                            message.push_str(explanation);
                        }
                        violations.push(record(
                            compiled.rule,
                            object,
                            message,
                            vec![endpoint.location().clone()],
                        ));
                    }
                    continue;
                }
            };
            violations.push(violation(compiled.rule, object, default_message, related));
        }
    }
    Ok(violations)
}

fn violation(
    rule: &Rule,
    object: &Node,
    default_message: String,
    related: Vec<Location>,
) -> Violation {
    record(
        rule,
        object,
        rule.message.clone().unwrap_or(default_message),
        related,
    )
}

fn record(rule: &Rule, object: &Node, message: String, related: Vec<Location>) -> Violation {
    Violation {
        severity: rule.severity,
        rule: rule.id.clone(),
        subject: object
            .string(Attr::Identifier)
            .expect("a validated SpecObject has an ID")
            .to_owned(),
        message,
        location: object.location().clone(),
        related,
    }
}

fn compile<'a>(
    store: &Store,
    rule: &'a Rule,
    type_name: &str,
) -> Result<Compiled<'a>, ConfigurationError> {
    let error = |message| ConfigurationError::for_rule(&rule.id, message);
    let resolve = |id: &str, kind: Kind| {
        store
            .find(id)
            .filter(|handle| store.node(*handle).is_some_and(|node| node.kind() == kind))
            .ok_or_else(|| error(format!("{id:?} is not a {kind:?}")))
    };
    let object_type = resolve(type_name, Kind::SpecObjectType)?;
    let check = match &rule.check {
        Check::Present { attribute } | Check::Equals { attribute, .. } => {
            let definition = store
                .find(attribute)
                .filter(|id| {
                    store.node(object_type).is_some_and(|kind| {
                        kind.children()
                            .iter()
                            .any(|child| child.role == Role::SpecAttributes && child.node == *id)
                    })
                })
                .ok_or_else(|| {
                    error(format!(
                        "attribute {attribute:?} is not owned by {type_name:?}"
                    ))
                })?;
            let equals = if let Check::Equals { value, .. } = &rule.check {
                let node = store
                    .node(definition)
                    .expect("owned attribute definition is in the store");
                Some(
                    Expected::resolve(store, node, value)
                        .map_err(|message| error(format!("attribute {attribute:?}: {message}")))?,
                )
            } else {
                None
            };
            ResolvedCheck::Attribute { definition, equals }
        }
        Check::Text(check) => ResolvedCheck::Text(
            ResolvedTextCheck::compile(store, check, object_type).map_err(error)?,
        ),
        Check::EveryRelated {
            direction,
            relation_type,
            predicate,
        } => ResolvedCheck::EveryRelated {
            direction: *direction,
            relation_type: resolve(relation_type, Kind::SpecRelationType)?,
            predicate: ResolvedPredicate::compile(store, predicate).map_err(error)?,
        },
        Check::RelatedCount {
            direction,
            relation_type,
            related_types,
            min,
            max,
        } => {
            if min.is_none() && max.is_none() || min.zip(*max).is_some_and(|(lo, hi)| lo > hi) {
                return Err(error(
                    "count requires min or max, with min no greater than max".into(),
                ));
            }
            let relation_type = resolve(relation_type, Kind::SpecRelationType)?;
            let mut eligible = HashSet::new();
            for name in related_types {
                if !eligible.insert(resolve(name, Kind::SpecObjectType)?) {
                    return Err(error(format!("duplicate related object type {name:?}")));
                }
            }
            ResolvedCheck::RelatedCount {
                direction: *direction,
                relation_type,
                eligible,
                min: *min,
                max: *max,
            }
        }
    };
    let when = rule
        .when
        .as_ref()
        .map(|predicate| ResolvedPredicate::compile(store, predicate))
        .transpose()
        .map_err(error)?;
    Ok(Compiled {
        rule,
        object_type,
        check,
        when,
    })
}

type LinkKey = (Direction, NodeId, NodeId);

struct Link {
    endpoint: NodeId,
    relation: NodeId,
    first: bool,
}

fn relevant_links(store: &Store, rules: &[Compiled<'_>]) -> HashMap<LinkKey, Vec<Link>> {
    let types: HashSet<_> = rules
        .iter()
        .filter_map(|rule| match rule.check {
            ResolvedCheck::RelatedCount {
                direction,
                relation_type,
                ..
            }
            | ResolvedCheck::EveryRelated {
                direction,
                relation_type,
                ..
            } => Some((direction, relation_type)),
            ResolvedCheck::Attribute { .. } | ResolvedCheck::Text(_) => None,
        })
        .collect();
    let mut result: HashMap<_, Vec<_>> = HashMap::new();
    if types.is_empty() {
        return result;
    }
    let mut seen = HashSet::new();
    for (id, relation) in store.of_kind(Kind::SpecRelation) {
        let relation_type = relation
            .reference(Role::Type)
            .expect("a validated relation has a type");
        let source = relation
            .reference(Role::Source)
            .expect("a validated relation has a source");
        let target = relation
            .reference(Role::Target)
            .expect("a validated relation has a target");
        for (direction, subject, endpoint) in [
            (Direction::Incoming, target, source),
            (Direction::Outgoing, source, target),
        ] {
            let key = (direction, relation_type, subject);
            if types.contains(&(direction, relation_type)) {
                result.entry(key).or_default().push(Link {
                    endpoint,
                    relation: id,
                    first: seen.insert((key, endpoint)),
                });
            }
        }
    }
    result
}

pub(super) fn explicit_value<'a>(
    store: &'a Store,
    object: &Node,
    definition: NodeId,
) -> Option<&'a Node> {
    object
        .children()
        .iter()
        .filter(|child| child.role == Role::Values)
        .filter_map(|child| store.node(child.node))
        .find(|value| value.reference(Role::Definition) == Some(definition))
}

impl Expected {
    pub(super) fn resolve(
        store: &Store,
        definition: &Node,
        literal: &Literal,
    ) -> Result<Self, String> {
        let scalar = match (definition.kind(), literal) {
            (Kind::AttributeDefinitionString, Literal::Text(text)) => {
                Value::String(text.clone().into())
            }
            (Kind::AttributeDefinitionBoolean, Literal::Boolean(value)) => Value::Boolean(*value),
            (Kind::AttributeDefinitionInteger, Literal::Integer(value)) => Value::Integer(*value),
            (Kind::AttributeDefinitionReal, Literal::Integer(value)) => Value::Float(*value as f64),
            (Kind::AttributeDefinitionReal, Literal::Real(value)) if value.is_finite() => {
                Value::Float(*value)
            }
            (Kind::AttributeDefinitionDate, Literal::Text(text)) => {
                return OffsetDateTime::parse(text, &Rfc3339)
                    .map(Self::Date)
                    .map_err(|error| format!("invalid RFC 3339 date: {error}"));
            }
            (Kind::AttributeDefinitionXhtml, Literal::Text(text)) => {
                return normalize_xhtml(text).map(Self::Xhtml);
            }
            (Kind::AttributeDefinitionEnumeration, Literal::Enumeration(ids)) => {
                let datatype = definition
                    .reference(Role::Type)
                    .and_then(|id| store.node(id))
                    .expect("a validated definition has a datatype");
                let available: HashSet<_> = datatype
                    .children()
                    .iter()
                    .filter(|child| child.role == Role::SpecifiedValues)
                    .map(|child| child.node)
                    .collect();
                let mut expected = HashSet::new();
                for id in ids {
                    let entry = store
                        .find(id)
                        .filter(|entry| available.contains(entry))
                        .ok_or_else(|| format!("{id:?} does not belong to the enumeration"))?;
                    if !expected.insert(entry) {
                        return Err(format!("duplicate enumeration literal {id:?}"));
                    }
                }
                return Ok(Self::Enumeration(expected));
            }
            (kind, _) => return Err(format!("equals operand is incompatible with {kind:?}")),
        };
        Ok(Self::Scalar(scalar))
    }

    pub(super) fn matches(&self, store: &Store, value: &Node) -> bool {
        match self {
            Self::Scalar(expected) => value.attribute(Attr::TheValue) == Some(expected),
            Self::Date(expected) => {
                value
                    .string(Attr::TheValue)
                    .and_then(|text| OffsetDateTime::parse(text, &Rfc3339).ok())
                    == Some(*expected)
            }
            Self::Xhtml(expected) => value
                .children()
                .iter()
                .find(|child| child.role == Role::TheValue)
                .and_then(|child| store.node(child.node))
                .and_then(|node| {
                    node.payloads()
                        .iter()
                        .find(|payload| payload.kind == Payload::Xhtml)
                })
                .is_some_and(|payload| &payload.content == expected),
            Self::Enumeration(expected) => {
                let mut literals = value
                    .references()
                    .iter()
                    .filter(|reference| reference.role == Role::Values);
                literals.clone().count() == expected.len()
                    && literals.all(|reference| {
                        reference.resolved.is_some_and(|id| expected.contains(&id))
                    })
            }
        }
    }
}
