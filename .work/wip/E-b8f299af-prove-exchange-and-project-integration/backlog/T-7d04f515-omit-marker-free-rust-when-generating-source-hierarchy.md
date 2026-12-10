---
{
  "id": "T-7d04f515",
  "kind": "task",
  "title": "Omit marker-free Rust when generating source hierarchy",
  "status": "backlog",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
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

- [ ] With `source-hierarchy = true` and a valid authored document, both orders
  of the authored file and the marker-free Rust file omit the Rust resource.
- [ ] Neither ordinary attributes nor their absence can turn a marker-free
  Rust-only input into a successfully generated document.
