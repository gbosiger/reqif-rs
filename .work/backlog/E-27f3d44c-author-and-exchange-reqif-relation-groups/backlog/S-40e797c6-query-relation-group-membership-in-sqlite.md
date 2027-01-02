---
{
  "id": "S-40e797c6",
  "kind": "story",
  "title": "Query relation-group membership in SQLite",
  "status": "backlog",
  "parent": "E-27f3d44c",
  "depends_on": [
    "T-3212cfb1"
  ],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Query relation-group membership in SQLite

A reviewer using the local requirements index needs to see all links in a named trace group and, starting from a link, every group that includes it. Both lookups should work from the SQLite snapshot without reopening the authoring files.

## Behavior

Index validated `RelationGroup` records and their resolved member references alongside existing relation records. In `crates/cargo-req/src/snapshot.rs`, add document-scoped group and membership tables. Store the group's ID, type, name, source and target specification IDs, and source metadata. A membership references the group and relation by document and ID; use a key that supports forward lookup and an index for reverse lookup. Store membership once and reuse the existing relation records for query results. Specifications need not be indexed separately for these lookups.

Add two exact-ID commands in `crates/cargo-req/src/query.rs` (proposed names):

```sh
cargo req query --index requirements.sqlite --document system group-members GROUP-TRACE
cargo req query --index requirements.sqlite --document system relation-groups REL-001
```

Return the selected group and its relation records, or the selected relation and its group records, respectively. Use the existing read-only JSON envelope and document selection, order members by relation ID and groups by group ID, and distinguish an unknown ID from a known record with no matches.

Version the additive snapshot schema. Preserve existing query commands on older snapshots, report the actual schema version, and tell users of either membership command on a v1 snapshot to rebuild with `cargo req index`. Keep the existing atomic replacement workflow and document both commands and the rebuild path in `book/src/reference/cli.md`.

## Acceptance criteria

- [ ] The group lookup returns every member relation with its type and endpoints, in relation-ID order.
- [ ] The reverse lookup returns every group for a relation with each group's type and source and target specification IDs, in group-ID order.
- [ ] Both lookups return an empty array for a known record with no matches and an error for an unknown ID in the selected document.
- [ ] Identical IDs in two document scopes never produce cross-document results.
- [ ] Existing commands still work on a v1 snapshot; either new command gives a rebuild diagnostic, and reindexing at the same path makes both new commands available.

Verification: use one relation shared by two groups, one ungrouped relation, one empty group, and two document scopes that reuse group and relation IDs. Query from outside the source checkout to verify the lookups use only the index.
