---
{
  "id": "T-21c03a98",
  "kind": "task",
  "title": "Decide when declarative rules can replace Lua policies",
  "status": "done",
  "parent": "E-e08c1d24",
  "depends_on": [
    "S-c6639c8b"
  ],
  "implementer": "agent",
  "reviewer": "agent",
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

- [x] The maintainer receives a migration note with working rule conversions,
  gaps and a recommendation on keeping or deprecating Lua policy and report
  entry points. Where adoption evidence is unavailable, the note says what
  remains unverified.

## Migration assessment

Keep both Lua entry points. Prefer the declarative format when it directly
expresses the check; there is no deprecation or compatibility-window change.

| Existing use | Migration evidence | Recommendation |
|---|---|---|
| Lua demo: require explicit `AD-STATUS = "valid"` | [`rules.toml`](../../../../examples/lua-policy-demo/rules.toml) matches the Lua check on valid, missing, and wrong values. | Use the native equality rule. |
| Lua demo: require an incoming `SRT-VERIFIES` | The translated count rule matches the demo on a present and a missing verifier. It also checks the typed relation against the current joined document on index refresh. | Use a `min = 1` count; add endpoint types when eligibility matters. |
| Lua demo: print requirement and verification counts | The explicit report still prints `requirements: 1` and `verification relations: 1`. Declarative rules return diagnostics rather than custom report text. | Keep `cargo req lua SCRIPT` for reports. Indexed JSON can support separate tools. |
| S-Core demo: apply the pinned project policy | The Lua adapter reads the actual `policy.json`; comparison still matches upstream field, ID, link, graph and wording diagnostics. The first declarative checks cannot represent the regexes, ID-part counts, linked-ID rules, wording checks or every-endpoint graph predicates. | Keep the project adapter and its comparison probe. |

Both automatic forms can select warning or error severity and use a custom
message and a subject location. Declarative count failures attach the locations
of distinct eligible endpoints. Lua can report arbitrary related identifiers,
generate context-specific text, and combine checks across objects. A minimum
count cannot enforce that every linked endpoint passes a predicate.

For example, consider requiring a linked object's rank to be at least that of
the subject, except when two explicit conditions jointly permit an exception.
That would require comparing values across a relation and grouping predicates;
it is not expressible as a fixed equality plus a count. This is hypothetical,
not observed adoption evidence or a requirement to add a domain-specific rule.

Only the repository demos and the pinned upstream comparator were available.
Compatibility with other projects' automatic policies and explicit reports,
including how frequently they use custom diagnostics, is unverified. Revisit
deprecation only with representative downstream examples, working migrations
for their automatic checks, and a separate replacement for report workflows.


## Acceptance record

2026-12-30T14:04:15+00:00 — agent: Verified both working demo translations, the explicit report output, and continued S-Core policy parity. The assessment identifies unsupported graph predicates and custom reporting/evidence, separates hypothetical examples from observed needs, and recommends retaining both Lua entry points pending downstream evidence.
