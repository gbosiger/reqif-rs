---
{
  "id": "S-1f943774",
  "kind": "story",
  "title": "Load and query a document from another Rust project",
  "status": "done",
  "parent": "E-a7e9b086",
  "depends_on": [
    "T-51e46be0"
  ],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Load and query a document from another Rust project

A library adopter wants to load fragments, traverse a typed relation and select its target without depending on parser internals.

## Behavior

Use a small downstream crate outside this workspace with one source defining an object and another referencing it. Then try a broken reference and inspect the diagnostic's source location.

## Acceptance criteria

- [x] The example compiles and resolves the declared target through the documented public API.
- [x] Invalid input yields an actionable source diagnostic without a partial store.

## Verification

Fetched both dependencies into a separate Cargo project over authenticated
GitHub HTTPS at `5bd329bb9ea124dd3a165885f9493e4c5cc8722c`. The exact published
example built and ran on Rust 1.91.0. `cargo tree -i reqif-core` showed one
shared core instance for the application and TOML adapter.

Changing the second fragment's target to `REQ-MISSING` still allowed both
fragments to load; the join returned only diagnostics. The external program
asserted that the missing target diagnostic pointed to `design.toml` and that
the reported byte range covered exactly `"REQ-MISSING"`. The book now pins
both dependencies and the source example to that tested revision.


## Acceptance record

2026-12-09T10:51:34+00:00 — agent: Independent reviewer reconstructed a standalone pinned Git consumer and ran both examples on Rust 1.91.0 offline. The relation resolved, cargo tree confirmed one core instance, and the broken target pointed to exactly its design.toml byte range without a Store.
