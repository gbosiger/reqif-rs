//! Span-preserving compact YAML authoring for ReqIF resources.

use std::{collections::HashSet, ops::Range};

use reqif_core::{
    authoring::{
        AuthoringResource, AuthoringValue, AuthoringValueKind, Declaration, add_source_locator,
    },
    events::Value,
    loader::ResourceLoader,
    source::LoadedSource,
    store::{Diagnostic, ResourceStore},
};
use saphyr_parser::{Event, Parser, ScalarStyle, Span};

const UTF8_BOM: char = '\u{feff}';

/// Loads compact YAML fragments without resolving cross-resource references.
pub struct YamlLoader;

impl ResourceLoader for YamlLoader {
    fn load(&self, source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
        load(source)
    }
}

/// Builds an unjoined resource from one compact YAML source.
pub fn load(source: LoadedSource) -> Result<ResourceStore, Vec<Diagnostic>> {
    let buffer = source.buffer();
    let input = buffer.strip_prefix(UTF8_BOM).unwrap_or(buffer);
    let authoring = parse_authoring_at(&source, input, buffer.len() - input.len())?;
    let mut resource = ResourceStore::new(source);
    resource.append_authoring(authoring);
    Ok(resource)
}

/// Parses a complete compact YAML document embedded at `offset` in `source`.
pub fn parse_authoring_at(
    source: &LoadedSource,
    input: &str,
    offset: usize,
) -> Result<AuthoringResource, Vec<Diagnostic>> {
    let root = parse_value_at(source, input, offset)?;
    let root_fields = mapping(source, &root)?;
    if root_fields.len() != 1 || root_fields[0].0 != "reqif" {
        return Err(vec![diagnostic(
            source,
            root.span.clone(),
            "YAML document must contain only a `reqif` mapping",
        )]);
    }
    let reqif = &root_fields[0].1;
    let fields = mapping(source, reqif)?;
    let mut authoring = AuthoringResource::default();
    for (family, value) in fields {
        if !compact_family(family) {
            return Err(vec![diagnostic(
                source,
                value.span.clone(),
                format!("unknown compact ReqIF field {family:?}"),
            )]);
        }
        let values: Vec<AuthoringValue> = if singleton_family(family) {
            if !matches!(value.kind, AuthoringValueKind::Table(_)) {
                return Err(vec![diagnostic(
                    source,
                    value.span.clone(),
                    "expected a singleton YAML mapping",
                )]);
            }
            vec![value.clone()]
        } else {
            let AuthoringValueKind::Array(values) = &value.kind else {
                return Err(vec![diagnostic(
                    source,
                    value.span.clone(),
                    "expected a YAML sequence of mappings",
                )]);
            };
            if let Some(invalid) = values
                .iter()
                .find(|value| !matches!(value.kind, AuthoringValueKind::Table(_)))
            {
                return Err(vec![diagnostic(
                    source,
                    invalid.span.clone(),
                    "expected a YAML sequence of mappings",
                )]);
            }
            values.clone()
        };
        for value in values {
            let mut declaration = Declaration {
                family: family.clone(),
                value,
                modules: Vec::new(),
            };
            add_source_locator(source, &mut declaration).map_err(|error| vec![error])?;
            authoring.declarations.push(declaration);
        }
    }
    Ok(authoring)
}

/// Parses one YAML value embedded at `offset` in `source`.
pub fn parse_value_at(
    source: &LoadedSource,
    input: &str,
    offset: usize,
) -> Result<AuthoringValue, Vec<Diagnostic>> {
    let end = offset.checked_add(input.len());
    if end.and_then(|end| source.buffer().get(offset..end)) != Some(input) {
        return Err(vec![diagnostic(
            source,
            offset.min(source.buffer().len())..offset.min(source.buffer().len()),
            "YAML fragment does not match the original source range",
        )]);
    }
    if input.starts_with(UTF8_BOM) {
        return Err(vec![diagnostic(
            source,
            offset..offset + UTF8_BOM.len_utf8(),
            "a UTF-8 BOM is only allowed once at the start of a standalone YAML file",
        )]);
    }
    if let Some(position) = directive(input) {
        return Err(vec![diagnostic(
            source,
            offset + position..offset + position + 1,
            "YAML directives are not supported",
        )]);
    }
    let mut byte_indices = Vec::new();
    for (index, character) in input.char_indices() {
        // Check the raw printable set before Saphyr can mistake a NUL for EOF.
        if !matches!(
            character,
            '\t' | '\n' | '\r' | '\u{20}'..='\u{7e}' | '\u{85}'
                | '\u{a0}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}'
        ) {
            let start = offset + index;
            return Err(vec![diagnostic(
                source,
                start..start + character.len_utf8(),
                format!("invalid raw YAML character U+{:04X}", u32::from(character)),
            )]);
        }
        // Parser markers count decoded characters; core spans index original UTF-8 bytes.
        byte_indices.push(index);
    }
    byte_indices.push(input.len());
    let mut events = Vec::new();
    for event in Parser::new_from_str(input) {
        match event {
            Ok((event, span)) => events.push((event, span)),
            Err(error) => {
                let at = offset
                    + byte_indices
                        .get(error.marker().index())
                        .copied()
                        .unwrap_or(input.len());
                return Err(vec![diagnostic(
                    source,
                    at..at,
                    format!("invalid YAML: {}", error.info()),
                )]);
            }
        }
    }
    let mut cursor = Cursor {
        source,
        events: &events,
        index: 0,
        offset,
        byte_indices: &byte_indices,
    };
    cursor.expect(|event| matches!(event, Event::StreamStart), "YAML stream")?;
    cursor.expect(
        |event| matches!(event, Event::DocumentStart(_)),
        "YAML document",
    )?;
    let value = cursor.value()?;
    cursor.expect(
        |event| matches!(event, Event::DocumentEnd),
        "end of YAML document",
    )?;
    if cursor.next_is(|event| matches!(event, Event::DocumentStart(_))) {
        let span = cursor
            .events
            .get(cursor.index)
            .map(|(_, span)| cursor.span(*span))
            .unwrap_or(0..0);
        return Err(vec![
            cursor.error(span, "multiple YAML documents are not supported"),
        ]);
    }
    cursor.expect(
        |event| matches!(event, Event::StreamEnd),
        "end of YAML stream",
    )?;
    if cursor.index != events.len() {
        return Err(vec![
            cursor.error(0..0, "multiple YAML documents are not supported"),
        ]);
    }
    Ok(value)
}

fn mapping<'a>(
    source: &LoadedSource,
    value: &'a AuthoringValue,
) -> Result<&'a [(String, AuthoringValue)], Vec<Diagnostic>> {
    match &value.kind {
        AuthoringValueKind::Table(fields) => Ok(fields),
        _ => Err(vec![diagnostic(
            source,
            value.span.clone(),
            "expected a YAML mapping",
        )]),
    }
}

fn compact_family(family: &str) -> bool {
    matches!(
        family,
        "datatype"
            | "attribute-definition"
            | "spec-object-type"
            | "specification-type"
            | "spec-relation-type"
            | "relation-group-type"
            | "spec-object"
            | "specification"
            | "spec-hierarchy"
            | "spec-relation"
            | "defaults"
            | "annotations"
            | "declarations"
    )
}

fn singleton_family(family: &str) -> bool {
    matches!(family, "defaults" | "annotations" | "declarations")
}

struct Cursor<'a, 'input> {
    source: &'a LoadedSource,
    events: &'a [(Event<'input>, Span)],
    index: usize,
    offset: usize,
    byte_indices: &'a [usize],
}

impl Cursor<'_, '_> {
    fn value(&mut self) -> Result<AuthoringValue, Vec<Diagnostic>> {
        let Some((event, event_span)) = self.events.get(self.index) else {
            return Err(vec![self.error(0..0, "expected a YAML value")]);
        };
        self.index += 1;
        let span = self.span(*event_span);
        match event {
            Event::Scalar(value, style, anchor, tag) => {
                self.properties(*anchor, tag.is_some(), span.clone())?;
                let span = if span.is_empty() {
                    self.empty_block_header(*style, span.start).unwrap_or(span)
                } else {
                    span
                };
                let kind = scalar(value, *style)
                    .map_err(|message| vec![diagnostic(self.source, span.clone(), message)])?;
                Ok(AuthoringValue { kind, span })
            }
            Event::SequenceStart(anchor, tag) => {
                self.properties(*anchor, tag.is_some(), span.clone())?;
                let start = span.start;
                let mut values = Vec::new();
                while !self.next_is(|event| matches!(event, Event::SequenceEnd)) {
                    values.push(self.value()?);
                }
                let end = self.take_end("end of YAML sequence")?;
                Ok(AuthoringValue {
                    kind: AuthoringValueKind::Array(values),
                    span: start..end,
                })
            }
            Event::MappingStart(anchor, tag) => {
                self.properties(*anchor, tag.is_some(), span.clone())?;
                let start = span.start;
                let mut fields = Vec::new();
                let mut names = HashSet::new();
                while !self.next_is(|event| matches!(event, Event::MappingEnd)) {
                    let key = self.value()?;
                    let AuthoringValueKind::Scalar(Value::String(key)) = key.kind else {
                        return Err(vec![diagnostic(
                            self.source,
                            key.span,
                            "YAML mapping keys must be strings",
                        )]);
                    };
                    let value = self.value()?;
                    let key = key.into_owned();
                    if key == "<<" {
                        return Err(vec![diagnostic(
                            self.source,
                            value.span,
                            "YAML merge keys are not supported",
                        )]);
                    }
                    if !names.insert(key.clone()) {
                        return Err(vec![diagnostic(
                            self.source,
                            value.span,
                            format!("duplicate YAML key {key:?}"),
                        )]);
                    }
                    fields.push((key, value));
                }
                let end = self.take_end("end of YAML mapping")?;
                Ok(AuthoringValue {
                    kind: AuthoringValueKind::Table(fields),
                    span: start..end,
                })
            }
            Event::Alias(_) => Err(vec![diagnostic(
                self.source,
                span,
                "YAML aliases are not supported",
            )]),
            _ => Err(vec![diagnostic(self.source, span, "expected a YAML value")]),
        }
    }

    fn properties(
        &self,
        anchor: usize,
        tagged: bool,
        span: Range<usize>,
    ) -> Result<(), Vec<Diagnostic>> {
        if anchor != 0 {
            return Err(vec![diagnostic(
                self.source,
                span,
                "YAML anchors are not supported",
            )]);
        }
        if tagged {
            return Err(vec![diagnostic(
                self.source,
                span,
                "YAML tags are not supported",
            )]);
        }
        Ok(())
    }

    fn next_is(&self, predicate: impl FnOnce(&Event<'_>) -> bool) -> bool {
        self.events
            .get(self.index)
            .is_some_and(|(event, _)| predicate(event))
    }

    fn take_end(&mut self, expected: &str) -> Result<usize, Vec<Diagnostic>> {
        let (_, span) = self
            .events
            .get(self.index)
            .ok_or_else(|| vec![self.error(0..0, format!("expected {expected}"))])?;
        self.index += 1;
        Ok(self.span(*span).end)
    }

    fn expect(
        &mut self,
        predicate: impl FnOnce(&Event<'_>) -> bool,
        expected: &str,
    ) -> Result<(), Vec<Diagnostic>> {
        let Some((event, span)) = self.events.get(self.index) else {
            return Err(vec![self.error(0..0, format!("expected {expected}"))]);
        };
        if !predicate(event) {
            return Err(vec![
                self.error(self.span(*span), format!("expected {expected}")),
            ]);
        }
        self.index += 1;
        Ok(())
    }

    fn span(&self, span: Span) -> Range<usize> {
        let byte = |index| {
            self.byte_indices
                .get(index)
                .copied()
                .unwrap_or_else(|| *self.byte_indices.last().unwrap_or(&0))
        };
        self.offset + byte(span.start.index())..self.offset + byte(span.end.index())
    }

    fn empty_block_header(&self, style: ScalarStyle, at: usize) -> Option<Range<usize>> {
        let indicator = match style {
            ScalarStyle::Literal => '|',
            ScalarStyle::Folded => '>',
            _ => return None,
        };
        // Saphyr reports a zero-width span after skipping the header and any blank lines
        // and indentation. Only that whitespace separates the header line from `at`.
        let (previous, previous_span) = self.events.get(self.index.checked_sub(2)?)?;
        let lower_bound = if matches!(previous, Event::DocumentStart(false)) {
            self.offset // An implicit document start reuses the first node's span.
        } else {
            self.span(*previous_span).end
        };
        let prefix = self.source.buffer().get(lower_bound..at)?;
        let prefix = prefix.trim_end_matches([' ', '\r', '\n']);
        // The preceding event bounds any key or value on the header line. Only YAML
        // structural indicators and separation whitespace may precede the header here.
        let line = prefix.rsplit(['\r', '\n']).next()?;
        let header = line.trim_start_matches([' ', '\t', '-', '?', ':']);
        let suffix = header.strip_prefix(indicator)?;
        let (modifiers, trailing) = suffix.split_once([' ', '\t']).unwrap_or((suffix, ""));
        let trailing = trailing.trim_start_matches([' ', '\t']);
        if !matches!(
            modifiers.as_bytes(),
            [] | [b'+' | b'-' | b'1'..=b'9']
                | [b'+' | b'-', b'1'..=b'9']
                | [b'1'..=b'9', b'+' | b'-']
        ) || !(trailing.is_empty() || trailing.starts_with('#'))
        {
            return None;
        }
        let header_start = lower_bound + (prefix.len() - header.len());
        Some(header_start..header_start + 1 + modifiers.len())
    }

    fn error(&self, span: Range<usize>, message: impl Into<String>) -> Diagnostic {
        diagnostic(self.source, span, message)
    }
}

fn scalar(value: &str, style: ScalarStyle) -> Result<AuthoringValueKind, String> {
    if style != ScalarStyle::Plain {
        return Ok(AuthoringValueKind::Scalar(Value::String(
            value.to_owned().into(),
        )));
    }
    if value.is_empty() || matches!(value, "null" | "Null" | "NULL" | "~") {
        return Err("YAML null values are not supported".into());
    }
    if value == "true" {
        return Ok(AuthoringValueKind::Scalar(Value::Boolean(true)));
    }
    if value == "false" {
        return Ok(AuthoringValueKind::Scalar(Value::Boolean(false)));
    }
    if value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("false") {
        return Err(
            "unsupported YAML boolean form; use lowercase true or false or quote it".into(),
        );
    }
    if canonical_integer(value) {
        return value
            .parse::<i64>()
            .map(|value| AuthoringValueKind::Scalar(Value::Integer(value)))
            .map_err(|_| "YAML integer is outside the supported i64 range".into());
    }
    if canonical_float(value) {
        return value
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
            .map(|value| AuthoringValueKind::Scalar(Value::Float(value)))
            .ok_or_else(|| "YAML real must be finite".into());
    }
    let lower = value.to_ascii_lowercase();
    let unsigned = lower.strip_prefix(['-', '+']).unwrap_or(lower.as_str());
    if matches!(lower.as_str(), ".inf" | "+.inf" | "-.inf" | ".nan")
        || unsigned.starts_with("0x")
        || unsigned.starts_with("0o")
        || unsigned.starts_with("0b")
        || unsigned
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte == b'_')
            && unsigned.contains('_')
        || noncanonical_integer(value)
        || noncanonical_number(value)
    {
        return Err("unsupported YAML numeric form; use a decimal number or quote it".into());
    }
    Ok(AuthoringValueKind::Scalar(Value::String(
        value.to_owned().into(),
    )))
}

fn canonical_integer(value: &str) -> bool {
    let digits = value.strip_prefix('-').unwrap_or(value);
    !digits.is_empty()
        && digits.bytes().all(|byte| byte.is_ascii_digit())
        && (digits == "0" || !digits.starts_with('0'))
}

fn noncanonical_integer(value: &str) -> bool {
    let digits = value
        .strip_prefix('-')
        .or_else(|| value.strip_prefix('+'))
        .unwrap_or(value);
    !digits.is_empty()
        && digits.bytes().all(|byte| byte.is_ascii_digit())
        && (value.starts_with('+') || (digits.len() > 1 && digits.starts_with('0')))
}

fn noncanonical_number(value: &str) -> bool {
    let first = value
        .strip_prefix(['-', '+'])
        .unwrap_or(value)
        .as_bytes()
        .first()
        .copied();
    first.is_some_and(|byte| byte.is_ascii_digit() || byte == b'.')
        && value.bytes().all(|byte| {
            byte.is_ascii_digit() || matches!(byte, b'_' | b'+' | b'-' | b'.' | b'e' | b'E')
        })
}

fn canonical_float(value: &str) -> bool {
    let value = value
        .strip_prefix('-')
        .or_else(|| value.strip_prefix('+'))
        .unwrap_or(value);
    let (mantissa, exponent) = value
        .split_once(['e', 'E'])
        .map_or((value, None), |(left, right)| (left, Some(right)));
    if value.matches(['e', 'E']).count() > 1 {
        return false;
    }
    let mantissa_valid = if let Some((integer, fraction)) = mantissa.split_once('.') {
        !integer.is_empty()
            && !fraction.is_empty()
            && integer.bytes().all(|byte| byte.is_ascii_digit())
            && fraction.bytes().all(|byte| byte.is_ascii_digit())
            && (integer == "0" || !integer.starts_with('0'))
    } else {
        canonical_integer(mantissa)
    };
    let exponent_valid = exponent.is_none_or(|exponent| {
        let digits = exponent.strip_prefix(['-', '+']).unwrap_or(exponent);
        !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
    });
    mantissa_valid && exponent_valid && (mantissa.contains('.') || exponent.is_some())
}

fn directive(input: &str) -> Option<usize> {
    let mut offset = 0;
    for raw_line in input.split_inclusive(['\r', '\n']) {
        if raw_line.starts_with('%') {
            return Some(offset);
        }
        // Saphyr also skips leading document-end markers before looking for directives.
        let line = raw_line
            .strip_prefix("...")
            .filter(|rest| rest.is_empty() || rest.starts_with([' ', '\t', '\r', '\n']))
            .unwrap_or(raw_line)
            .trim_matches([' ', '\t', '\r', '\n']);
        if !line.is_empty() && !line.starts_with('#') {
            break;
        }
        offset += raw_line.len();
    }
    None
}

fn diagnostic(source: &LoadedSource, span: Range<usize>, message: impl Into<String>) -> Diagnostic {
    Diagnostic::at(source.path(), Some(span), message)
}
