---
{
  "id": "T-cefd5e48",
  "kind": "task",
  "title": "Define portability of generated annotation IDs",
  "status": "backlog",
  "parent": "E-a7e9b086",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Define portability of generated annotation IDs

A team comparing exports from different checkouts needs a clear contract for annotation object IDs, relation IDs and evidence paths.

## Scope

Compare two copies of the same workspace. The CLI supplies a locator path in `crates/cargo-req/src/main.rs`, while annotation lifting in `crates/reqif-core/src/authoring.rs` builds ID evidence from the diagnostic source path. Check both default and prefixed object IDs, generated relations and configured evidence values. Decide before changing hashes or published identifiers.

## Acceptance criteria

- [ ] Reproducible two-checkout comparison identifies which fields change and why.
- [ ] The chosen path and migration contract is recorded in the provenance reference, with a follow-up ticket if implementation changes are required.
