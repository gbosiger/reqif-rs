---
{
  "id": "T-1c174533",
  "kind": "task",
  "title": "Specify compatibility between compact and imported types",
  "status": "backlog",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Specify compatibility between compact and imported types

A requirements author wants to know whether a compact object can use a type declared in structural TOML or imported from ReqIF XML.

## Scope

Compare key resolution in `crates/reqif-core/src/authoring.rs` with the reverse-direction example in `crates/reqif-toml/tests/compact.rs` (structural object with a compact type). Check both directions; imported definitions lack compact keys. Document the compatibility boundary before proposing a key-binding feature.

Confirmed with a compact file that declares one type with a `text` key and a
second file that assigns `values = {text = "A requirement"}`. Joining the two
TOML files works. Exporting the types to ReqIF XML and substituting that input
fails at the type reference: `type "SOT-REQ" has no compact attribute keys`.

## Acceptance criteria

- [ ] The authoring guide names which combinations work, how to author a valid mixed batch, and what happens when compact keys are unavailable.
