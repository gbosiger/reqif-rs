---
{
  "id": "E-a7e9b086",
  "kind": "epic",
  "title": "Make the core model a reliable library boundary",
  "status": "backlog",
  "parent": null,
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Make the core model a reliable library boundary

A downstream Rust project needs to join source fragments and query a validated model through a small, explainable API.

## Scope and delivery

Audit current invariants and callers first. Keep one schema authority, deterministic joins, source diagnostics and validated read-only queries as a baseline for comparison. Treat `book/src/internals/incremental.md` as a proposal. Measure before choosing a storage change.

## Acceptance criteria

- [ ] An external crate can use the documented interface to join, query and diagnose a representative document.
- [ ] Any proposed change to the model or source boundary states its benefit and compatibility costs against the existing implementation.
