use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
};

use serde::Deserialize;
use serde_json::{Value as Json, json};

use super::{Metamodel, NeedType, attribute_id, id};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Extras {
    needs_extra_links: BTreeMap<String, LinkLabels>,
    graph_checks: BTreeMap<String, Graph>,
    prohibited_words_checks: BTreeMap<String, Wording>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LinkLabels {
    #[serde(rename = "incoming")]
    _incoming: String,
    #[serde(rename = "outgoing")]
    _outgoing: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TypeMetadata {
    prefix: Option<String>,
    parts: Option<u32>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(rename = "color")]
    _color: Option<String>,
    #[serde(rename = "style")]
    _style: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Graph {
    needs: Selection,
    check: BTreeMap<String, Expression>,
    explanation: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    include: String,
    condition: Expression,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Expression {
    Atom(String),
    Group(Group),
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Group {
    And(Vec<Expression>),
    Or(Vec<Expression>),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wording {
    #[serde(default)]
    types: Vec<String>,
    title: Option<Vec<String>>,
    content: Option<Vec<String>>,
}

struct Type<'a> {
    metadata: TypeMetadata,
    options: BTreeMap<&'a str, (bool, String)>,
}

impl<'a> Type<'a> {
    fn resolve(model: &'a Metamodel, directive: &str, need: &'a NeedType) -> Result<Self> {
        let metadata: TypeMetadata = serde_yaml::from_value(serde_yaml::to_value(&need.metadata)?)?;
        let base = &model.needs_types_base_options;
        let mut options = BTreeMap::new();
        for (mandatory, patterns) in [
            (true, &base.mandatory_options),
            (true, &need.mandatory_options),
            (false, &base.optional_options),
            (false, &need.optional_options),
        ] {
            for (field, pattern) in patterns {
                if options
                    .insert(field.as_str(), (mandatory, pattern.clone()))
                    .is_some()
                {
                    return Err(format!("{directive}: duplicate option {field:?}").into());
                }
            }
        }
        if !options.contains_key("id") {
            let prefix = metadata
                .prefix
                .clone()
                .unwrap_or_else(|| format!("{directive}__"));
            if prefix.is_empty()
                || !prefix
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
            {
                return Err(format!("{directive}: unsupported ID prefix {prefix:?}").into());
            }
            options.insert("id", (true, format!("^{prefix}[0-9a-z_]+$")));
        }
        if !options["id"].0 || metadata.parts == Some(0) {
            return Err(format!("{directive}: invalid identifier constraints").into());
        }
        Ok(Self { metadata, options })
    }
}

pub(super) fn generate(model: &Metamodel) -> Result<String> {
    let extras: Extras = serde_yaml::from_value(serde_yaml::to_value(&model.policy)?)?;
    let types = model
        .needs_types
        .iter()
        .map(|(name, need)| {
            Type::resolve(model, name, need).map(|resolved| (name.as_str(), resolved))
        })
        .collect::<Result<BTreeMap<_, _>>>()?;
    let declared_links: BTreeSet<_> = extras
        .needs_extra_links
        .keys()
        .map(String::as_str)
        .chain(["links", "parent_needs"])
        .collect();
    let used_links: BTreeSet<_> = model
        .needs_types
        .values()
        .flat_map(|need| {
            need.mandatory_links
                .keys()
                .chain(need.optional_links.keys())
                .map(String::as_str)
        })
        .collect();
    let mut rules = Vec::new();
    let mut companions = 0;
    for (directive, kind) in &types {
        rules.extend(field_rules(directive, kind)?);
        let need = &model.needs_types[*directive];
        let mut seen = BTreeSet::new();
        for (required, links) in [(true, &need.mandatory_links), (false, &need.optional_links)] {
            for (link, allowed) in links {
                if !declared_links.contains(link.as_str())
                    || !seen.insert(link)
                    || kind.options.contains_key(link.as_str())
                {
                    return Err(format!("{directive}: unknown or duplicate link {link:?}").into());
                }
                let allowed = allowed
                    .as_str()
                    .ok_or_else(|| format!("{directive}.{link}: expected target type list"))?;
                let names = match allowed {
                    "ANY" => types.keys().copied().collect(),
                    _ => csv(allowed)?,
                };
                let patterns = names
                    .into_iter()
                    .map(|name| {
                        types
                            .get(name)
                            .ok_or_else(|| {
                                format!("{directive}.{link}: unknown target type {name:?}").into()
                            })
                            .and_then(|kind| pattern(&kind.options["id"].1))
                    })
                    .collect::<Result<Vec<_>>>()?;
                let relation_type = id("SRT-SCORE", link);
                let label = format!("s-core.link.{link}.{directive}");
                let predicate = json!({"field": {"value": "identifier", "test": {"matches": patterns.join("|")}}});
                rules.push(rule(
                    directive,
                    &format!("{label}.id-pattern"),
                    json!({
                        "every": {"outgoing": relation_type, "predicate": predicate},
                    }),
                ));
                if required {
                    companions += 1;
                    rules.push(rule(
                        directive,
                        &format!("{label}.required"),
                        json!({"outgoing": relation_type, "min": 1}),
                    ));
                }
            }
        }
    }

    for (name, graph) in &extras.graph_checks {
        let included = csv(&graph.needs.include)?;
        if !included.iter().all(|name| types.contains_key(name)) {
            return Err(format!("{name}: unknown graph selector type").into());
        }
        if graph.check.is_empty() || graph.explanation.is_empty() {
            return Err(format!("{name}: missing graph check or explanation").into());
        }
        let selected = included
            .into_iter()
            .map(|name| id("SOT-SCORE", name))
            .collect::<Vec<_>>();
        let condition = lower(&types, &declared_links, &graph.needs.condition)?;
        for (link, check) in &graph.check {
            if !used_links.contains(link.as_str()) {
                return Err(format!(
                    "{name}: graph check has no declared relation type for {link:?}"
                )
                .into());
            }
            let rule_id = if graph.check.len() == 1 {
                format!("s-core.graph.{name}")
            } else {
                format!("s-core.graph.{name}.{link}")
            };
            rules.push(json!({
                "id": rule_id,
                "object_types": selected,
                "message": graph.explanation,
                "when": condition,
                "require": {"every": {
                    "outgoing": id("SRT-SCORE", link),
                    "predicate": lower(&types, &declared_links, check)?,
                }},
            }));
        }
    }

    for (name, wording) in &extras.prohibited_words_checks {
        let selected: Vec<_> = types
            .iter()
            .filter(|(_, kind)| {
                wording.types.is_empty()
                    || wording
                        .types
                        .iter()
                        .any(|tag| kind.metadata.tags.contains(tag))
            })
            .map(|(name, _)| *name)
            .collect();
        if selected.is_empty() || (wording.title.is_none() && wording.content.is_none()) {
            return Err(format!("{name}: wording check has no types or fields").into());
        }
        for tag in &wording.types {
            if !types.values().any(|kind| kind.metadata.tags.contains(tag)) {
                return Err(format!("{name}: unknown wording tag {tag:?}").into());
            }
        }
        for (field, words) in [("title", &wording.title), ("content", &wording.content)] {
            if let Some(words) = words {
                let rule_id = if wording.title.is_some() && wording.content.is_some() {
                    format!("s-core.wording.{name}.{field}")
                } else {
                    format!("s-core.wording.{name}")
                };
                let selectors: Vec<_> = selected.iter().map(|name| id("SOT-SCORE", name)).collect();
                let definitions: Vec<_> = selected
                    .iter()
                    .map(|name| attribute_id(name, field))
                    .collect();
                rules.push(json!({
                    "id": rule_id,
                    "object_types": selectors,
                    "require": {"text": {
                        "field": {"attributes": definitions}, "test": {"forbidden_words": words}, "optional": true,
                    }},
                }));
            }
        }
    }

    let authored = model.needs_types_base_options.mandatory_options.len()
        + model.needs_types_base_options.optional_options.len()
        + model
            .needs_types
            .values()
            .map(|kind| {
                kind.mandatory_options.len()
                    + kind.optional_options.len()
                    + kind.mandatory_links.len()
                    + kind.optional_links.len()
                    + usize::from(kind.metadata.contains_key("parts"))
            })
            .sum::<usize>()
        + extras.graph_checks.len()
        + extras.prohibited_words_checks.len();
    let effective = rules.len() - companions;
    let body = toml::to_string(&json!({"rule": rules}))?;
    Ok(format!(
        "# @generated by s-core-xtask; do not edit.\n\
         # Derived from the Apache-2.0 metamodel; see ../upstream/README.md.\n\
         # {authored} authored entries; {effective} effective cases; {companions} companion required-link counts.\n\n{body}"
    ))
}

fn field_rules(directive: &str, kind: &Type<'_>) -> Result<Vec<Json>> {
    let mut rules = Vec::with_capacity(kind.options.len() + 1);
    for (field, (required, source_pattern)) in &kind.options {
        let value = if *field == "id" {
            json!("identifier")
        } else {
            json!({"attribute": attribute_id(directive, field)})
        };
        let mut entry = rule(
            directive,
            &format!("s-core.option.{field}.{directive}"),
            json!({"text": {
                "field": value, "test": {"pattern": pattern(source_pattern)?},
                "optional": !required, "empty_as_missing": true, "zero_as_missing": *field == "version",
            }}),
        );
        entry["message"] = json!(format!("{field} must follow pattern `{source_pattern}`"));
        rules.push(entry);
    }
    rules.push(rule(directive, &format!("s-core.id-parts.{directive}"), json!({
        "text": {"field": "identifier", "test": {"parts": {"separator": "__", "count": kind.metadata.parts.unwrap_or(3)}}},
    })));
    Ok(rules)
}

fn rule(directive: &str, rule_id: &str, require: Json) -> Json {
    json!({"id": rule_id, "object_type": id("SOT-SCORE", directive), "require": require})
}

fn csv(input: &str) -> Result<Vec<&str>> {
    let names = input.split(',').map(str::trim).collect::<Vec<_>>();
    if names.contains(&"") {
        return Err(format!("invalid empty entry in {input:?}").into());
    }
    Ok(names)
}

fn pattern(input: &str) -> Result<String> {
    let outside_any = input.replace(r"[\s\S]", "");
    if !input.starts_with('^')
        || input.trim_end_matches('$').contains('$')
        || input.ends_with("$$")
        || ["(?", "++", "*+", "?+", "&&", "~~", "--", "[[", "{"]
            .iter()
            .any(|part| input.contains(part))
        || outside_any
            .match_indices('\\')
            .any(|(index, _)| !matches!(outside_any.as_bytes().get(index + 1), Some(b'd' | b'.')))
    {
        return Err(format!("unsupported upstream regex {input:?}").into());
    }
    // Python re.match starts at the beginning, and its terminal $ also
    // matches immediately before one final LF.
    let translated = match input.strip_suffix('$') {
        Some(prefix) => format!(r"\A(?:{prefix}(?:\n)?\z)"),
        None => format!(r"\A(?:{input})"),
    };
    regex::Regex::new(&translated)
        .map_err(|error| format!("invalid upstream pattern {input:?}: {error}"))?;
    Ok(translated)
}

fn lower(
    types: &BTreeMap<&str, Type<'_>>,
    links: &BTreeSet<&str>,
    expression: &Expression,
) -> Result<Json> {
    let atom = match expression {
        Expression::Atom(atom) => atom,
        Expression::Group(group) => {
            let (operator, children) = match group {
                Group::And(children) => ("all", children),
                Group::Or(children) => ("any", children),
            };
            if children.len() < 2 {
                return Err(format!("upstream {operator} requires at least two operands").into());
            }
            let children = children
                .iter()
                .map(|clause| lower(types, links, clause))
                .collect::<Result<Vec<_>>>()?;
            return Ok(json!({operator: children}));
        }
    };
    let parts: Vec<_> = atom.split(' ').collect();
    let [field, operator, rhs] = parts.as_slice() else {
        return Err(format!("unsupported upstream predicate {atom:?}").into());
    };
    if links.contains(field) {
        // Upstream compares the known link list with a string, even when it
        // spells "[]". A valid ReqIF document projects missing edges to [].
        return match (*operator, *rhs) {
            ("!=", "[]") => Ok(json!({"constant": true})),
            _ => Err(format!("unsupported upstream link predicate {atom:?}").into()),
        };
    }
    let value = if *field == "id" {
        json!("identifier")
    } else {
        let definitions: Vec<_> = types
            .iter()
            .filter(|(_, kind)| {
                kind.options.contains_key(*field) || matches!(*field, "title" | "content")
            })
            .map(|(name, _)| attribute_id(name, field))
            .collect();
        if definitions.is_empty() || *field == "version" {
            return Err(format!("unsupported upstream predicate field {field:?}").into());
        }
        json!({"attributes": definitions})
    };
    let operator = match *operator {
        "==" => "equals",
        "!=" => "not_equals",
        "contains" => "contains",
        _ => return Err(format!("unsupported upstream predicate {atom:?}").into()),
    };
    Ok(json!({"field": {"value": value, "test": {operator: rhs}, "report_missing": true}}))
}
