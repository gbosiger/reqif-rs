---
{
  "id": "T-51e46be0",
  "kind": "task",
  "title": "Review reqif-core invariants and public API",
  "status": "done",
  "parent": "E-a7e9b086",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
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

- [x] The handoff identifies public contracts and prioritized findings with a caller, a reproducer or a coverage gap, and a recommended next change.
- [x] Confirmed problems that warrant changes are split into bounded tickets with compatibility expectations.

## Findings and boundary

The crate Rustdoc and book now direct consumers to format loaders,
`Store::join`, read-only store/node queries and resolved handles. Model metadata,
events, `ResourceBuilder`, and spanned authoring syntax serve adapter and
validation code. Adapters keep ownership and original source positions when
lowering syntax; joining remaps local handles, resolves datatype and definition
families, and validates cardinality, ownership and graph links before returning
a store. Existing core and format tests cover these invariants and the
loader's request-order behavior.

- A large caller-supplied offset overflowed in both the reusable offset sink
  and TOML extraction. T-cb31bdaa preserves valid shifts and sink diagnostics
  while rejecting spans that cannot fit.
- The CLI and TOML adapter mutate fields of unjoined fragments, so tightening
  their visibility today would break existing callers. T-5c922ae6 records the
  additive migration scope and the source-hierarchy and marker-filtering
  behaviors it must preserve. Consumers do not need this syntax surface.
- The XML import/re-export issue in T-ba922a9f shows where broader adapter events
  might eventually need more information: the current reference event preserves
  the model role and symbolic ID, but not a wire format's concrete tag.

Keep the current schema and validated-store boundary. Evidence from a separate
Rust consumer belongs to S-1f943774; measurements before a source-store redesign
belong to T-9311c65a.


## Acceptance record

2026-12-08T20:56:18+00:00 — agent: Independent reviewer traced loader, builder, join and query behavior and verified warning-free Rustdoc and rendered book. The ticket record documents the resulting consumer boundary, gaps and scoped follow-ups.
