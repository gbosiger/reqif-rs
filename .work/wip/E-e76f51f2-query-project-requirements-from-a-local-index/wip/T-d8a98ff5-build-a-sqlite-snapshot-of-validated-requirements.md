---
{
  "id": "T-d8a98ff5",
  "kind": "task",
  "title": "Build a SQLite snapshot of validated requirements",
  "status": "wip",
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

- [ ] A two-root workspace fixture with the same object ID in both roots
  produces distinct records and preserves each resolved typed edge within its
  own document.
- [ ] The snapshot exposes the original file and position when available for
  the Rustdoc declaration and `implements` evidence in `reqif-coverage-demo`,
  including when an alternative ID supplies no file path.
- [ ] A successful refresh replaces the previous snapshot, including
  removing records deleted from source; a failed refresh leaves the previous
  snapshot queryable.
- [ ] The snapshot contract documents the schema version, document selection
  and build time, and the scope, ID, and source-location fields available to
  query consumers.
