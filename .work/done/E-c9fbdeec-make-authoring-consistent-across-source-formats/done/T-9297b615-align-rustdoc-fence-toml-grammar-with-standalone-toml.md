---
{
  "id": "T-9297b615",
  "kind": "task",
  "title": "Align Rustdoc fence TOML grammar with standalone TOML",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Align Rustdoc fence TOML grammar with standalone TOML

A Rustdoc author needs the same TOML value grammar as a standalone compact TOML
author, including multiline inline tables with trailing commas.

## Scope

T-0fbbd9ef reproduced an accepted standalone value that failed inside Rustdoc
because `reqif-rust` uses `toml_edit` 0.22 and `reqif-toml` uses 0.25.
Share the standalone parser version and keep decoded-to-original byte spans.
Fences still require direct fields, so ordinary TOML tables remain out of
scope. Native Rust syntax and unrelated parser dependencies are separate.

## Acceptance criteria

- [x] A multiline inline `values` table with a trailing comma lowers equivalently
  from standalone TOML and a Rustdoc fence.
- [x] One `toml_edit` family is used in the CLI dependency graph, and existing
  Rustdoc original-byte diagnostic tests still pass.

The regression fails with the original 0.22 parser and passes with 0.25. It
checks shared string and integer values, type and definition references, and
the exact original bytes of the quoted escape and hexadecimal literal.
`cargo tree --locked -p cargo-req --invert toml_edit` reports one version
through both adapters. The workspace tests and adapter Clippy and Rustdoc
checks passed.

Independent review passed all 93 relevant tests on Rust 1.91 and verified
malformed tokens, duplicate keys and unterminated inline tables against
their original Rust bytes.


## Acceptance record

2026-12-22T16:25:53+00:00 — agent: Independent review passed all 93 adapter and CLI tests on Rust 1.91. Confirmed one parse-only dependency, exact malformed token and EOF spans, and the direct-field restriction. The recovered workspace suite also passed.
