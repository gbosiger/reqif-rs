---
{
  "id": "T-7d04f515",
  "kind": "task",
  "title": "Omit marker-free Rust when generating source hierarchy",
  "status": "done",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Omit marker-free Rust when generating source hierarchy

A CLI caller enabling the generated source view needs its reported resource
count to depend on authored requirements, not on the ordering of ordinary
Rust source files. T-c4b55727 reproduced an extra resource when Rust containing
only `#[derive(Debug)] struct Foo;` came first in the configured files.

## Scope

The CLI attaches the hierarchy request to the first pre-join fragment;
`reqif-core/src/authoring.rs` can then retain that fragment despite no registered
annotations. Preserve the document-wide request without making the fragment
count as authored input. Preserve parsing, registered annotation handling, and
metadata ordering.

## Acceptance criteria

- [x] With `source-hierarchy = true` and a valid authored document, both orders
  of the authored file and the marker-free Rust file omit the Rust resource.
- [x] Neither ordinary attributes nor their absence can turn a marker-free
  Rust-only input into a successfully generated document.

Both CLI regressions failed on the previous build. After resolving candidates,
the hierarchy request can now move to a retained fragment and the unregistered
Rust file is omitted. Both input orders produce identical XML. Rust-only
documents with or without ordinary attributes report the same empty-input
failure. The library regression verifies the omitted resource and the core
test verifies registered evidence and its original span.

A separate CLI probe with a registered Rust declaration kept its object,
`reqif-rust:Marked` locator and hierarchy reference; the schema-valid XML was
identical with or without the marker-free file in the list. Locked workspace
tests on stable and Rust 1.91, strict Clippy, formatting, Rustdoc and mdBook passed.

Independent review passed 167 tests across core, Rust, TOML and the CLI.
Scratch probes verified that mixed structural and candidate fragments retain
their authored model data and that moving the ignored Rust file through every
position preserves authored resource order and produces identical XML.


## Acceptance record

2026-12-10T22:00:42+00:00 — agent: Independent reviewer passed 167 tests and verified empty-resource rejection, registered evidence provenance, preservation of mixed legacy data, and byte-identical XML while reordering ignored files. Stable and Rust 1.91 workspace checks passed.
