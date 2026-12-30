---
{
  "id": "T-d8a98ff5",
  "kind": "task",
  "title": "Build a SQLite snapshot of validated requirements",
  "status": "done",
  "parent": "E-e76f51f2",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Build a SQLite snapshot of validated requirements

Add an explicit CLI operation to build a local SQLite snapshot from selected,
independently joined Cargo workspace roots. The query stories will open that
snapshot without invoking discovery.

## Scope

Persist document scopes, SpecObjects with their type IDs and authored fields,
and SpecRelations with relation ID, type, source and target. Keep explicit
attribute values keyed by definition ID so a consumer can distinguish native
values from display text and missing values. Use actual ReqIF IDs within each
scope. Save each record's available filesystem path and original source
position separately from its optional alternative ID. Rust lexical locators
are useful item names, but cannot supply a path. XML imports may only have a
location in the XML and an optional locator from another checkout.

Build a new snapshot explicitly, reuse the existing validation pipeline including
configured policies, and publish the completed database in one step. Index
object types and relation endpoints. `check` and XML export remain usable
without an index.

## Acceptance criteria

- [x] A two-root workspace fixture with the same object ID in both roots
  produces distinct records and preserves each resolved typed edge within its
  own document.
- [x] The snapshot exposes the original file and position when available for
  the Rustdoc declaration and `implements` evidence in `reqif-coverage-demo`,
  including when an alternative ID supplies no file path.
- [x] A successful refresh replaces the previous snapshot, including
  removing records deleted from source; a failed refresh leaves the previous
  snapshot queryable.
- [x] The snapshot contract documents the schema version, document selection
  and build time, and the scope, ID, and source-location fields available to
  query consumers.

## Verification

`cargo req --package reqif-coverage-demo index --output coverage.sqlite` writes a
versioned snapshot. The CLI regression tests use the actual entry point to
verify two independent document scopes, typed endpoints, native explicit data,
provenance at the Rustdoc fence and `implements` attribute, and a complete
refresh after a policy failure left the previous bytes untouched. They also
exercise rejection of an aliased input and unrelated output file.

The `--workspace` smoke test indexed all four demo roots. The index reports
`IMPL-FN-ADD` at `examples/coverage-demo/src/lib.rs:29` and its separate test
evidence at line 36. A sidecar at the destination blocked replacement and
preserved the previous file.

Stable and Rust 1.91 each passed 267 locked workspace tests and doctests.
Formatting, strict Clippy, Rustdoc and mdBook passed. An optimized build also
indexed the existing 3,800- and 19,000-object mixed-format fixtures, with a
matching number of relations in each. All seven value families, relation
attributes, SQLite integrity and foreign keys, and index-backed type and
endpoint lookup plans checked out. These are storage smoke checks; the query
story will measure repeated CLI lookups separately.

## Review

The two `cargo test -p cargo-req --test cli --locked index_` acceptance tests
passed. Rebuilt the 3,800- and 19,000-object corpora and checked both with
SQLite integrity and foreign-key validation, counts, typed endpoints, relation
attributes, all seven value families, and query plans for type and endpoint
indexes. Accepted the snapshot contract for S-0c7930f5.


## Acceptance record

2026-12-30T13:34:34+00:00 — agent: Both index CLI tests passed; the two mixed-format snapshots passed SQLite integrity and foreign-key validation, stored all seven value families and typed endpoints, and used indexed lookup plans.
