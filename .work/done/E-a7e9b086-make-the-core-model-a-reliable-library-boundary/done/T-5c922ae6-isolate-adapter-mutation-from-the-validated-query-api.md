---
{
  "id": "T-5c922ae6",
  "kind": "task",
  "title": "Isolate adapter mutation from the validated query API",
  "status": "done",
  "parent": "E-a7e9b086",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Isolate adapter mutation from the validated query API

Keep downstream library consumers on a narrow read-only query interface while
giving adapters a supported way to build or tag unjoined fragments.

## Scope

`ResourceStore::source` can be replaced after parsing, and adapters can mutate
`authoring` directly. `cargo-req` writes source-hierarchy metadata and inspects
pending declarations to omit marker-free files; `reqif-toml` appends parsed
declarations. Inventory those callers, then design an additive migration before
considering visibility changes to fields used by existing adapters.

## Acceptance criteria

- [x] The chosen API supports existing source-hierarchy and marker-filtering workflows without editing unrelated fragment state.
- [x] The plan explains what source-level compatibility is preserved and which tests pin the migration.

## Result

The CLI uses `ResourceStore` methods to check pending declarations, set source
origin, and request a hierarchy. The TOML adapter uses the existing
`append_authoring` method. Existing public fields and the validated query API
remain source-compatible. A change to field visibility would require a separate
compatibility decision.

The locked workspace suite passed, including CLI tests for marker-free Rust
and Markdown, structural TOML source hierarchy, and mixed inputs. Formatting,
Clippy, Rustdoc and mdBook passed.


## Acceptance record

2026-12-09T10:51:26+00:00 — agent: Independent reviewer traced CLI filtering, candidate-only Rust fragments, source hierarchy metadata, TOML append ordering and public field compatibility. Locked workspace tests, Clippy, formatting and docs passed.
