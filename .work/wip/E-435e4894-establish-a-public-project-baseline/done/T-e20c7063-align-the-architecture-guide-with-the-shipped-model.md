---
{
  "id": "T-e20c7063",
  "kind": "task",
  "title": "Align the architecture guide with the shipped model",
  "status": "done",
  "parent": "E-435e4894",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Align the architecture guide with the shipped model

A contributor should be able to follow the current parser and model boundaries without relying on removed types or mistaking a storage proposal for shipped code.

## Scope

Correct the nonexistent `SchemaEdge` example, distinguish test-time model consistency checks from runtime instance validation, and show YAML and Markdown in the loading diagram. Identify `ResourceStore` as the existing source-local boundary and label archive work as a proposal. Preserve the legacy TOML fixture in `AGENTS.md`.

## Acceptance criteria

- [x] The book builds and its model snippet compiles against `reqif-core` as shipped.
- [x] The diagram and descriptions match loader types, current validation stages, and what the workspace tests actually check.

## Verification

Extracted the model book snippet into a separate Cargo project using the
checkout's `reqif-core`. `cargo run` compiled and executed the containment
assertion. `mdbook build` passed in a fresh directory; the legacy TOML
fixture was kept intact.


## Acceptance record

2026-12-08T20:46:52+00:00 — agent: Independent reviewer compiled and ran the model snippet, built mdBook, checked loader stages and schema tests, and confirmed the corrected production structural TOML unresolved-definition path.
