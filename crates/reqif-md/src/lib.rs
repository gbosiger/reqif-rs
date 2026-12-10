//! Markdown extraction for YAML-backed ReqIF declaration fences.

use std::ops::Range;

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag};
use reqif_core::{
    authoring::{
        AuthoringResource, AuthoringValue, AuthoringValueKind, Declaration, add_source_locator,
        source_locator,
    },
    events::Value,
    loader::ResourceLoader,
    source::LoadedSource,
    store::{Diagnostic, ResourceStore},
};

/// Loads declarations from recognized Markdown fences.
pub struct MarkdownLoader;

impl ResourceLoader for MarkdownLoader {
    fn load(&self, source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
        load(source)
    }
}

/// Builds an unjoined resource from one Markdown source.
pub fn load(source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
    let authoring = extract(&source)?;
    let mut resource = ResourceStore::new(source);
    resource.append_authoring(authoring);
    Ok(resource)
}

fn extract(source: &LoadedSource) -> Result<AuthoringResource, Vec<Diagnostic>> {
    let mut authoring = AuthoringResource::default();
    let mut errors = Vec::new();
    for (event, range) in Parser::new_ext(source.buffer(), Options::empty()).into_offset_iter() {
        let Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) = event else {
            continue;
        };
        let Some(kind) = fence_kind(info.as_ref()) else {
            continue;
        };
        match fence_body(source, range) {
            Ok((body, offset)) => match declarations(source, kind, body, offset) {
                Ok(mut declarations) => authoring.declarations.append(&mut declarations),
                Err(mut diagnostics) => errors.append(&mut diagnostics),
            },
            Err(error) => errors.push(error),
        }
    }
    if errors.is_empty() {
        Ok(authoring)
    } else {
        Err(errors)
    }
}

enum FenceKind<'a> {
    Document,
    Direct(&'static str),
    Declaration(&'a str),
    Annotation(&'a str),
}

fn fence_kind(info: &str) -> Option<FenceKind<'_>> {
    let info = info.strip_prefix('{')?.strip_suffix('}')?;
    match info {
        "reqif-yaml" => Some(FenceKind::Document),
        "reqif-spec" => Some(FenceKind::Direct("spec-object")),
        "reqif-relation" => Some(FenceKind::Direct("spec-relation")),
        "reqif-specification" => Some(FenceKind::Direct("specification")),
        "reqif-hierarchy" => Some(FenceKind::Direct("spec-hierarchy")),
        _ => info
            .strip_prefix("reqif-declaration:")
            .filter(|name| valid_name(name))
            .map(FenceKind::Declaration)
            .or_else(|| {
                info.strip_prefix("reqif-annotation:")
                    .filter(|name| valid_name(name))
                    .map(FenceKind::Annotation)
            }),
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.split("::").all(|part| {
            let mut characters = part.chars();
            characters
                .next()
                .is_some_and(|character| character == '_' || character.is_alphabetic())
                && characters.all(|character| character == '_' || character.is_alphanumeric())
        })
}

fn fence_body(source: &LoadedSource, range: Range<usize>) -> Result<(&str, usize), Diagnostic> {
    let input = source.buffer();
    if range.start > 0 && input.as_bytes()[range.start - 1] != b'\n' {
        return Err(Diagnostic::at(
            source.path(),
            Some(range),
            "ReqIF Markdown fences must start at the beginning of a line",
        ));
    }
    let block = &input[range.clone()];
    let Some(open_end_relative) = block.find('\n') else {
        return Err(Diagnostic::at(
            source.path(),
            Some(range),
            "unterminated ReqIF Markdown fence",
        ));
    };
    let opening = block[..open_end_relative].trim_end_matches('\r');
    let Some(marker) = opening.as_bytes().first().copied() else {
        unreachable!("pulldown-cmark returned an empty fenced block");
    };
    if !matches!(marker, b'`' | b'~') {
        return Err(Diagnostic::at(
            source.path(),
            Some(range),
            "ReqIF Markdown fences must not be nested in Markdown containers",
        ));
    }
    let marker_len = opening.bytes().take_while(|byte| *byte == marker).count();
    let body_start = range.start + open_end_relative + 1;
    let mut cursor = body_start;
    while cursor < range.end {
        let line_end = input[cursor..range.end]
            .find('\n')
            .map_or(range.end, |relative| cursor + relative);
        let line = &input[cursor..line_end];
        let line = line.strip_suffix('\r').unwrap_or(line);
        let fence = line.trim_start_matches(' ');
        let indent = line.len() - fence.len();
        let count = fence.bytes().take_while(|byte| *byte == marker).count();
        if indent <= 3 && count >= marker_len && fence[count..].bytes().all(|byte| byte == b' ') {
            return Ok((&input[body_start..cursor], body_start));
        }
        cursor = if line_end < range.end {
            line_end + 1
        } else {
            line_end
        };
    }
    Err(Diagnostic::at(
        source.path(),
        Some(range),
        "unterminated ReqIF Markdown fence",
    ))
}

fn declarations(
    source: &LoadedSource,
    kind: FenceKind<'_>,
    body: &str,
    offset: usize,
) -> Result<Vec<Declaration>, Vec<Diagnostic>> {
    match kind {
        FenceKind::Document => {
            Ok(reqif_yaml::parse_authoring_at(source, body, offset)?.declarations)
        }
        FenceKind::Direct(family) => {
            let value = reqif_yaml::parse_value_at(source, body, offset)?;
            require_mapping(source, &value)?;
            let mut declaration = Declaration {
                family: family.into(),
                value,
                modules: Vec::new(),
            };
            add_source_locator(source, &mut declaration).map_err(|error| vec![error])?;
            Ok(vec![declaration])
        }
        FenceKind::Declaration(path) => {
            let fields = reqif_yaml::parse_value_at(source, body, offset)?;
            let entries = require_mapping(source, &fields)?;
            let Some((_, id)) = entries.iter().find(|(key, _)| key == "id") else {
                return Err(vec![error(
                    source,
                    fields.span.clone(),
                    "missing field `id`",
                )]);
            };
            let AuthoringValueKind::Scalar(Value::String(item)) = &id.kind else {
                return Err(vec![error(
                    source,
                    id.span.clone(),
                    "field `id` must be a string",
                )]);
            };
            let item = item.to_string();
            Ok(vec![candidate(
                source,
                "declaration-use",
                path,
                &item,
                "fields",
                fields,
            )?])
        }
        FenceKind::Annotation(path) => {
            let body = reqif_yaml::parse_value_at(source, body, offset)?;
            let entries = require_mapping(source, &body)?;
            for (key, value) in entries {
                if !matches!(key.as_str(), "item" | "target") {
                    return Err(vec![error(
                        source,
                        value.span.clone(),
                        format!("unknown annotation fence field {key:?}"),
                    )]);
                }
            }
            let item = field(source, &body, entries, "item")?.clone();
            if !matches!(item.kind, AuthoringValueKind::Scalar(Value::String(_))) {
                return Err(vec![error(
                    source,
                    item.span,
                    "field `item` must be a string",
                )]);
            }
            let target = field(source, &body, entries, "target")?.clone();
            let locator = source_locator(source, body.span.clone()).map_err(|error| vec![error])?;
            Ok(vec![Declaration {
                family: "annotation-use".into(),
                value: table(
                    vec![
                        ("path", string(path, body.span.clone())),
                        ("item", item),
                        ("target", target),
                        ("locator", string(locator, body.span.clone())),
                    ],
                    body.span,
                ),
                modules: Vec::new(),
            }])
        }
    }
}

fn candidate(
    source: &LoadedSource,
    family: &str,
    path: &str,
    item: &str,
    value_key: &str,
    value: AuthoringValue,
) -> Result<Declaration, Vec<Diagnostic>> {
    let span = value.span.clone();
    let locator = source_locator(source, span.clone()).map_err(|error| vec![error])?;
    Ok(Declaration {
        family: family.into(),
        value: table(
            vec![
                ("path", string(path, span.clone())),
                ("item", string(item, span.clone())),
                (value_key, value),
                ("locator", string(locator, span.clone())),
            ],
            span,
        ),
        modules: Vec::new(),
    })
}

fn require_mapping<'a>(
    source: &LoadedSource,
    value: &'a AuthoringValue,
) -> Result<&'a [(String, AuthoringValue)], Vec<Diagnostic>> {
    match &value.kind {
        AuthoringValueKind::Table(entries) => Ok(entries),
        _ => Err(vec![error(
            source,
            value.span.clone(),
            "ReqIF Markdown fence body must be a YAML mapping",
        )]),
    }
}

fn field<'a>(
    source: &LoadedSource,
    owner: &AuthoringValue,
    fields: &'a [(String, AuthoringValue)],
    name: &str,
) -> Result<&'a AuthoringValue, Vec<Diagnostic>> {
    fields
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
        .ok_or_else(|| {
            vec![error(
                source,
                owner.span.clone(),
                format!("missing field {name:?}"),
            )]
        })
}

fn table(entries: Vec<(&str, AuthoringValue)>, span: Range<usize>) -> AuthoringValue {
    AuthoringValue {
        kind: AuthoringValueKind::Table(
            entries
                .into_iter()
                .map(|(key, value)| (key.into(), value))
                .collect(),
        ),
        span,
    }
}

fn string(value: impl Into<String>, span: Range<usize>) -> AuthoringValue {
    AuthoringValue {
        kind: AuthoringValueKind::Scalar(Value::String(value.into().into())),
        span,
    }
}

fn error(source: &LoadedSource, span: Range<usize>, message: impl Into<String>) -> Diagnostic {
    Diagnostic::at(source.path(), Some(span), message)
}
