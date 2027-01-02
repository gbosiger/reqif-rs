---
{
  "id": "T-3212cfb1",
  "kind": "task",
  "title": "Validate relation groups after reference resolution",
  "status": "backlog",
  "parent": "E-27f3d44c",
  "depends_on": [
    "T-6d988397"
  ],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Validate relation groups after reference resolution

Make the validated `Store` the common place to check relation groups. A group and the specifications and relations it references may be loaded from different files within the same document.

## Scope

Implement the contract from T-6d988397 in `reqif-core`. Reuse the existing model associations and normal identifier and kind resolution before checking group membership. Traverse each referenced specification's nested `SpecHierarchy` using resolved object handles; reuse membership results for specifications shared by multiple groups rather than rewalking a hierarchy for every member link. Preserve the underlying `SpecRelation` records and use each member reference's original span for diagnostics. Keep declaration shape and cardinalities in the core model where possible.

## Acceptance criteria

- [ ] A joined document exposes valid groups through the existing generic query API, including groups whose type, endpoints, and member relations are declared in other resources.
- [ ] Invalid groups fail join with source-located diagnostics for the rules agreed in T-6d988397, without a second membership error for a reference that failed to resolve.
