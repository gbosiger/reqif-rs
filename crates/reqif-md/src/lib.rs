//! Markdown extraction for YAML-backed ReqIF declaration fences.

use std::{borrow::Cow, ops::Range};

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag};
use reqif_core::{
    authoring::{
        AuthoringResource, AuthoringValue, AuthoringValueKind, Declaration, add_source_locator,
        is_rust_macro_path, source_locator,
    },
    events::Value,
    loader::ResourceLoader,
    source::LoadedSource,
    store::{Diagnostic, ResourceStore},
};

const UTF8_BOM: char = '\u{feff}';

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
    let buffer = source.buffer();
    let input = buffer.strip_prefix(UTF8_BOM).unwrap_or(buffer);
    let offset = buffer.len() - input.len();
    if input.starts_with(UTF8_BOM) {
        return Err(vec![error(
            source,
            offset..offset + UTF8_BOM.len_utf8(),
            "a UTF-8 BOM is only allowed once at the start of a Markdown file",
        )]);
    }

    let markdown = normalize_bare_cr(input);
    let mut authoring = AuthoringResource::default();
    let mut errors = Vec::new();
    for (event, range) in Parser::new_ext(&markdown, Options::empty()).into_offset_iter() {
        let Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) = event else {
            continue;
        };
        let Some(kind) = fence_kind(info.as_ref()) else {
            continue;
        };
        match fence_body(source, &markdown, range, offset) {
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

fn normalize_bare_cr(input: &str) -> Cow<'_, str> {
    // pulldown-cmark does not reliably split on bare CR. Replace it one byte at
    // a time so ranges still index the original source used for parsing YAML.
    let mut bare_crs = input.match_indices('\r').filter_map(|(index, _)| {
        (input.as_bytes().get(index + 1) != Some(&b'\n')).then_some(index)
    });
    let Some(first) = bare_crs.next() else {
        return Cow::Borrowed(input);
    };

    let mut markdown = String::with_capacity(input.len());
    let mut start = 0;
    for end in std::iter::once(first).chain(bare_crs) {
        markdown.push_str(&input[start..end]);
        markdown.push('\n');
        start = end + 1;
    }
    markdown.push_str(&input[start..]);
    Cow::Owned(markdown)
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
            .filter(|name| is_rust_macro_path(name))
            .map(FenceKind::Declaration)
            .or_else(|| {
                info.strip_prefix("reqif-annotation:")
                    .filter(|name| is_rust_macro_path(name))
                    .map(FenceKind::Annotation)
            }),
    }
}

fn fence_body<'a>(
    source: &'a LoadedSource,
    markdown: &str,
    range: Range<usize>,
    offset: usize,
) -> Result<(&'a str, usize), Diagnostic> {
    let span = offset + range.start..offset + range.end;
    if range.start > 0 && markdown.as_bytes()[range.start - 1] != b'\n' {
        return Err(error(
            source,
            span,
            "ReqIF Markdown fences must start at the beginning of a line",
        ));
    }
    let Some((opening, body)) = markdown[range].split_once('\n') else {
        return Err(error(source, span, "unterminated ReqIF Markdown fence"));
    };
    let Some(marker) = opening.as_bytes().first().copied() else {
        unreachable!("pulldown-cmark returned an empty fenced block");
    };
    if !matches!(marker, b'`' | b'~') {
        return Err(error(
            source,
            span,
            "ReqIF Markdown fences must not be nested in Markdown containers",
        ));
    }
    let marker_len = opening.bytes().take_while(|byte| *byte == marker).count();
    let body_start = span.start + opening.len() + 1;
    let mut cursor = body_start;
    for line in body.split_inclusive('\n') {
        let contents = line.trim_end_matches(['\r', '\n']);
        let fence = contents.trim_start_matches(' ');
        let indent = contents.len() - fence.len();
        let count = fence.bytes().take_while(|byte| *byte == marker).count();
        if indent <= 3 && count >= marker_len && fence[count..].bytes().all(|byte| byte == b' ') {
            return Ok((&source.buffer()[body_start..cursor], body_start));
        }
        cursor += line.len();
    }
    Err(error(source, span, "unterminated ReqIF Markdown fence"))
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
