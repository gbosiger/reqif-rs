---
{
  "id": "T-21c03a98",
  "kind": "task",
  "title": "Decide when declarative rules can replace Lua policies",
  "status": "backlog",
  "parent": "E-e08c1d24",
  "depends_on": [
    "S-c6639c8b"
  ],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Decide when declarative rules can replace Lua policies

Give the maintainer a migration decision after trying declarative rules on
the shipped Lua example and any available downstream policies.

## Scope

Assess automatic validation separately from explicit `cargo req lua` reports.
The Lua demo contains both. Check support for diagnostic messages, severity and
related evidence, and identify behaviors that require arbitrary scripting or
report formatting. Use richer hypothetical examples, such as comparing
ranked values on related objects with an explicit grouped exception, to probe
the limits of the rule format. Keep those examples distinct from observed
policy needs; they do not require domain-specific features. If deprecation is
justified, propose the compatibility window and migration path. This task
does not remove Lua.

## Acceptance criteria

- [ ] The maintainer receives a migration note with working rule conversions,
  gaps and a recommendation on keeping or deprecating Lua policy and report
  entry points. Where adoption evidence is unavailable, the note says what
  remains unverified.
