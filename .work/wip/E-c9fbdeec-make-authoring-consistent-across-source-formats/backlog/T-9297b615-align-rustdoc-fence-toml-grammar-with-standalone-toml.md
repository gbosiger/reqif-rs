---
{
  "id": "T-9297b615",
  "kind": "task",
  "title": "Align Rustdoc fence TOML grammar with standalone TOML",
  "status": "backlog",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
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

- [ ] A multiline inline `values` table with a trailing comma lowers equivalently
  from standalone TOML and a Rustdoc fence.
- [ ] One `toml_edit` family is used in the CLI dependency graph, and existing
  Rustdoc original-byte diagnostic tests still pass.
