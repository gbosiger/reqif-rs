---
{
  "id": "T-51e46be0",
  "kind": "task",
  "title": "Review reqif-core invariants and public API",
  "status": "backlog",
  "parent": "E-a7e9b086",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Review reqif-core invariants and public API

Review the model, event and query layers for correctness and for what downstream projects would have to rely on.

## Scope

Inspect `model`, `events.rs`, `loader.rs`, `authoring.rs`, and `store.rs`. Trace inferred definitions, cardinality, ownership, cross-resource resolution, ordering and diagnostic provenance from input through public queries. Evaluate which public types are for consumers versus adapters. Compare actual types and paths to the internals book.

Start with `ResourceStore`'s mutable authoring syntax, public exhaustive events,
and the CLI's direct mutation of authoring internals for source hierarchies.
`NodeId` is store-local, `of_kind` is exact, `find` excludes alternative IDs,
and `reference` returns only the first resolved match; use `references()` for
multi-valued roles. The architecture guide was corrected in T-e20c7063.

The initial independent review reproduced two model validation bugs closed on
the public baseline: unused enumeration-profile validation (T-22546d62) and
duplicate `Content` in one event session (T-26078d69). Preserve their regression
checks when considering public API or source-boundary changes.

## Acceptance criteria

- [ ] The handoff identifies public contracts and prioritized findings with a caller, a reproducer or a coverage gap, and a recommended next change.
- [ ] Confirmed problems that warrant changes are split into bounded tickets with compatibility expectations.
