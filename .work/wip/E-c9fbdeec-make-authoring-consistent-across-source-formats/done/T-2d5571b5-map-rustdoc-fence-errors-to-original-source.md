---
{
  "id": "T-2d5571b5",
  "kind": "task",
  "title": "Map Rustdoc fence errors to original source",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Map Rustdoc fence errors to original source

A Rust author needs a fence diagnostic to point at the offending documentation.
Malformed TOML, bad fence structure, and missing IDs can currently point at an
unrelated first item attribute. T-0fbbd9ef reproduced `values = @` reporting
the preceding `#[allow(dead_code)]` rather than `@`.

## Scope

Use the existing Rustdoc source map to translate TOML parser spans and locate
fence structure and shape diagnostics. Prefer the offending value or table
span when available and the actual opener when there is no narrower token.
Preserve accepted syntax, lexical attachment and deferred profile errors.

## Acceptance criteria

- [x] Malformed TOML reports the original error bytes in cooked and ordinary
  documentation, including an escaped error token.
- [x] An unterminated or second fence points at its own opener, and invalid
  shapes point at their offending field/table or the actual opener if absent.

Four regression groups failed before the fix and all 20 adapter tests pass
after it. A CLI probe independently compared reported byte ranges against
the original Rust source: `\u{40}` in cooked CRLF documentation, the second
opener, an unclosed opener, and the erroneous numeric `id` were all exact.
Locked workspace tests passed on stable and Rust 1.91, together with strict
Clippy, formatting, Rustdoc and mdBook.

Independent review passed all 20 adapter tests and verified original spans
across ordinary, block, raw and cooked documentation, including escapes,
CRLF, EOF and source ordering. Accepted syntax and deferral were unchanged.


## Acceptance record

2026-12-11T08:49:29+00:00 — agent: Independent review passed all 20 adapter tests and checked original spans across ordinary, block, raw and cooked documentation, EOF, CRLF and ordering. Stable and Rust 1.91 workspace checks passed.
