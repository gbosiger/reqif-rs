---
{
  "id": "S-8de35c36",
  "kind": "story",
  "title": "Run the full S-Core TOML policy alongside Lua and Python",
  "status": "backlog",
  "parent": "E-39a95218",
  "depends_on": [
    "S-7ccbb888",
    "S-c2f7ede3"
  ],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Run the full S-Core TOML policy alongside Lua and Python

An S-Core demo maintainer wants to use the generic TOML rule engine during
the normal project check and compare its behavior with the Lua and upstream
Python implementations.

## Behavior

Extend the deterministic demo generator to emit a checked-in TOML policy
from the pinned input. It must account for base options, inferred ID
patterns and part counts, link target expansions (including `ANY` as known
ID patterns), per-endpoint graph predicates, and tag-scoped wording. Keep
the translator in the demo; `reqif-policy` runs ordinary project TOML.
Configure the demo to use its TOML policy by default and document how to
select the existing Lua adapter or run the pinned Python evaluator separately.

## Acceptance criteria

- [ ] The generator's `check` verifies the TOML artifact is reproducible and
  accounts for all 331 authored entries and 525 effective cases, with an
  error for unsupported input.
- [ ] The normal demo check uses only `rules.toml` and reports the rule,
  subject ID, and original source when a fixture fails.
- [ ] Paired fixtures compare violations for field, identifier, link, graph,
  and wording checks across TOML, Lua, and the pinned Python evaluator.
  The results include an unrelated project whose check remains independent.
