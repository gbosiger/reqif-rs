---
{
  "id": "E-39a95218",
  "kind": "epic",
  "title": "Express the complete S-Core policy set in TOML",
  "status": "done",
  "parent": null,
  "depends_on": [
    "S-c6639c8b",
    "S-75d88cad"
  ],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "feature/E-39a95218-express-the-complete-s-core-policy-set-in-toml",
  "base_branch": "master"
}
---
# Express the complete S-Core policy set in TOML

A project maintainer wants the same TOML policy engine for simple coverage
checks and for a complete real metamodel. Today the engine supports native
equality, explicit presence and distinct typed link counts. The S-Core demo
still uses a Lua adapter for the rest of the pinned policy. It should be
possible to express that complete policy using reusable TOML rules.

## Scope and delivery

Extend `reqif-policy` with reusable text, identifier, wording, and endpoint
predicates, including type selection and Boolean composition. Keep native
presence and distinct eligible counts compatible with existing TOML. Resolve
identifiers and evaluate against the joined Store. The engine must not depend
on the S-Core metamodel, fixture IDs, Lua, or Python.

Generate the S-Core TOML rules from the same pinned upstream policy input as
the current Lua adapter. Make TOML the demo's normal project policy. Keep Lua
as an independently selectable project policy and the upstream Python
evaluator as a parallel validation and comparison option. Scope parity to
the 331 authored entries and 525 effective cases characterized in T-4363953e,
including defaults and inferred constraints. Standalone upstream Python
checks outside that policy set are not part of this migration.

## Acceptance criteria

- [x] With only the generated TOML policy configured, `cargo req --package
  reqif-s-core-demo check` passes the original demo and rejects representative
  invalid fields, identifiers, links, graph endpoints, and wording at their
  source locations.
- [x] The standalone TOML project policy and the selectable Lua policy agree
  with the pinned Python evaluator on shared fixtures covering every pinned
  rule family. Regeneration validates the complete set and rejects unsupported
  rules instead of omitting them.
- [x] A separate project can author rules with the same TOML primitives and
  its own object, attribute, and relation IDs.

## Verification

The demo now uses the generic TOML policy for `check`, `export`, and `index`.
The generator drift checks cover 331 authored entries and 525 effective cases.
TOML, Lua, and the pinned Python callbacks agree on 1,867 violations across
1,736 fixture objects and 254 relations, with exact source spans checked for
both CLI paths. The unrelated-root integration test and independently authored
policy fixtures verify project scoping and generic behavior. The full workspace
suite passed on stable Rust and Rust 1.91.


## Acceptance record

2026-12-30T16:13:47+00:00 — agent: Reviewed the three accepted stories, the generic independent project tests, generated TOML policy for all pinned cases, and three-way CLI/Python comparison with original source diagnostics. Verified all four demo roots and compatibility on stable and MSRV.
