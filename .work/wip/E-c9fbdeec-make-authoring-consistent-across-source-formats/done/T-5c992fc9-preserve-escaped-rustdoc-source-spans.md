---
{
  "id": "T-5c992fc9",
  "kind": "task",
  "title": "Preserve escaped Rustdoc source spans",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "fix/rustdoc-source-spans",
  "base_branch": "release/0.1.0"
}
---
# Preserve escaped Rustdoc source spans

A Rust author using explicit `#[doc = "..."]` strings needs diagnostics that
point to the original source bytes even when the TOML fence text is escaped.

## Scope

Keep `syn` responsible for parsing and decoding Rust; map decoded fence offsets
back to the literal spelling. Preserve normal line/block doc comments and raw
strings. Cover Unicode, escaped quotes, line continuations and original fence
locations. No changes to the existing release tag.

## Acceptance criteria

- [x] An escaped document's field diagnostic covers its exact original literal bytes.
- [x] A cooked string containing the marker in prose uses the actual opener; existing doc comment locations keep working.

The regression reproduced an opener in preceding prose on `v0.1.0`.
The fixed loader maps the decoded fence and field back to the original literal
without changing `syn`'s decoding. The integration test checks the escaped
opener, Unicode, escaped quotes, a CRLF continuation and the exact missing-type
diagnostic range. A raw-string control checks decoded values and original
spans; existing line and block comment tests still pass.

The CLI also reported `45..56` for a literal `\"MISSING\"`, and comparison
with the file bytes confirmed the range. Workspace tests on stable and Rust
1.91.0, formatting, Clippy, Rustdoc and mdBook all passed. Malformed TOML
syntax in a fence still uses the item's first attribute as the error anchor;
this change covers declarations and parsed value locations.


## Acceptance record

2026-12-10T14:42:26+00:00 — agent: Independent reviewer ran all 15 Rust adapter tests plus four probes for escaping, CRLF, UTF-8, continuations, raw literals and split doc forms. CLI probe verified the exact original bytes; locked workspace tests passed on stable and Rust 1.91.
