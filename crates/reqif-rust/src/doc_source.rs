use std::ops::Range;

#[derive(Default)]
pub(super) struct DocSource(Vec<Segment>);

struct Segment {
    text: Range<usize>,
    source: Range<usize>,
}

impl DocSource {
    pub(super) fn push_literal(
        &mut self,
        offset: usize,
        value: &str,
        literal: &syn::LitStr,
        source: &str,
    ) {
        let span = literal.span().byte_range();
        let checkpoint = self.0.len();
        let text_end = offset + value.len();
        let source_end = source
            .get(span.clone())
            .and_then(|spelling| literal_body(spelling, literal.suffix()))
            .and_then(|(body, prefix, cooked)| {
                let start = span.start + prefix;
                let end = start + body.len();
                if body == value {
                    self.push(offset..text_end, start..end);
                } else if cooked {
                    self.push_cooked(offset, value, start, body)?;
                } else {
                    return None;
                }
                Some(end)
            })
            .unwrap_or_else(|| {
                self.0.truncate(checkpoint);
                self.push(offset..text_end, span.start..span.start);
                span.end
            });
        // The documentation collector inserts a newline after each attribute.
        self.push(text_end..text_end + 1, source_end..source_end);
    }

    fn push(&mut self, text: Range<usize>, source: Range<usize>) {
        if !text.is_empty() {
            self.0.push(Segment { text, source });
        }
    }

    fn push_cooked(
        &mut self,
        mut offset: usize,
        mut value: &str,
        mut start: usize,
        mut body: &str,
    ) -> Option<()> {
        // syn decoded the literal. Walk its spelling to find how many source
        // bytes produced each decoded character, without interpreting its value.
        while !body.is_empty() {
            let plain_len = body.find(['\\', '\r']).unwrap_or(body.len());
            value = value.strip_prefix(&body[..plain_len])?;
            self.push(offset..offset + plain_len, start..start + plain_len);
            offset += plain_len;
            start += plain_len;
            body = &body[plain_len..];

            let rest = match body.as_bytes() {
                [] => break,
                [b'\\', b'\n' | b'\r', ..] => {
                    let rest = body[2..].trim_start_matches([' ', '\t', '\n', '\r']);
                    start += body.len() - rest.len();
                    body = rest;
                    continue;
                }
                [b'\\', b'x', ..] => body.get(4..)?,
                [b'\\', b'u', ..] => body.split_once('}')?.1,
                [b'\\', b'n' | b'r' | b't' | b'\\' | b'0' | b'\'' | b'"', ..]
                | [b'\r', b'\n', ..] => &body[2..],
                _ => return None,
            };
            let source_end = start + body.len() - rest.len();
            let decoded_len = value.chars().next()?.len_utf8();
            self.push(offset..offset + decoded_len, start..source_end);
            value = &value[decoded_len..];
            offset += decoded_len;
            start = source_end;
            body = rest;
        }
        value.is_empty().then_some(())
    }

    pub(super) fn span(&self, text: Range<usize>) -> Option<Range<usize>> {
        let first = self.byte_span(text.start)?;
        if text.is_empty() {
            return Some(first.start..first.start);
        }
        // Adjacent decoded offsets can straddle a source-line continuation.
        let last = self.byte_span(text.end - 1)?;
        Some(first.start..last.end)
    }

    fn byte_span(&self, byte: usize) -> Option<Range<usize>> {
        let segment = self
            .0
            .get(self.0.partition_point(|segment| segment.text.end <= byte))?;
        if segment.text.len() == segment.source.len() {
            let start = segment.source.start + byte - segment.text.start;
            Some(start..start + 1)
        } else {
            // Every byte of an escaped character maps to the entire escape.
            Some(segment.source.clone())
        }
    }
}

fn literal_body<'a>(spelling: &'a str, suffix: &str) -> Option<(&'a str, usize, bool)> {
    // proc-macro2 gives the synthesized literal for a doc comment the span of
    // the whole comment. Remove just the delimiters to recover its spelling.
    if let Some(body) = spelling
        .strip_prefix("///")
        .or_else(|| spelling.strip_prefix("//!"))
    {
        return Some((body.strip_suffix('\r').unwrap_or(body), 3, false));
    }
    if let Some(body) = spelling
        .strip_prefix("/**")
        .or_else(|| spelling.strip_prefix("/*!"))
    {
        return Some((body.strip_suffix("*/")?, 3, false));
    }

    let spelling = spelling.strip_suffix(suffix)?;
    if let Some(body) = spelling.strip_prefix('"') {
        return Some((body.strip_suffix('"')?, 1, true));
    }
    let raw = spelling.strip_prefix('r')?;
    let quote = raw.find('"')?;
    let hashes = &raw[..quote];
    let body = raw[quote + 1..].strip_suffix(hashes)?.strip_suffix('"')?;
    Some((body, quote + 2, false))
}
