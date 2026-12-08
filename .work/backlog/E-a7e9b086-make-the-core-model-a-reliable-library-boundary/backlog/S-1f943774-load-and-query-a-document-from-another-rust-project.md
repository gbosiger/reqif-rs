---
{
  "id": "S-1f943774",
  "kind": "story",
  "title": "Load and query a document from another Rust project",
  "status": "backlog",
  "parent": "E-a7e9b086",
  "depends_on": [
    "T-51e46be0"
  ],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Load and query a document from another Rust project

A library adopter wants to load fragments, traverse a typed relation and select its target without depending on parser internals.

## Behavior

Use a small downstream crate outside this workspace with one source defining an object and another referencing it. Then try a broken reference and inspect the diagnostic's source location.

## Acceptance criteria

- [ ] The example compiles and resolves the declared target through the documented public API.
- [ ] Invalid input yields an actionable source diagnostic without a partial store.
