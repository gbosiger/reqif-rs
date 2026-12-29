---
{
  "id": "S-c6639c8b",
  "kind": "story",
  "title": "Check requirement fields and typed links with declarative rules",
  "status": "backlog",
  "parent": "E-e08c1d24",
  "depends_on": [
    "T-d8a98ff5",
    "T-4363953e"
  ],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Check requirement fields and typed links with declarative rules

A requirements author wants every `SOT-REQUIREMENT` to have an explicit
`AD-STATUS` of `"valid"` and at least one incoming `SRT-VERIFIES` link. They
also want to write narrower rules, such as requiring exactly one verifier
from the test or inspection object types, without writing SQL.

## Behavior

Configure declarative rules in the existing project validation workflow.
Resolve type and attribute IDs against the validated model. Evaluate each
rule over the selected type using the indexed query view or an equivalent view
of the same current validated data. When refreshing an index, evaluate rules
before publishing the replacement. Prefer a batched set-based check to a SQL
query per object. Keep the existing meaning of warning and error diagnostics.

For endpoint coverage, filter by the exact relation type, direction, and
allowed related object types, then count distinct related objects against
the configured minimum and maximum. A type list is counted together; use
separate rules to require one object of each type. Parallel links to the same
object count once. Links to other types do not satisfy the count.

Use the first-slice decision in T-4363953e. Presence tests whether an explicit
value exists, so `false` and `0` are present. A count of eligible endpoints does
not prohibit a different endpoint from also being linked.

## Acceptance criteria

- [ ] The translated demo agrees with the existing Lua rules for valid data
  and for a missing or incorrect explicit status or missing verification
  link. A failed rule identifies the rule, subject ID, and original source
  location where available.
- [ ] A single count rule can require one or more eligible related objects
  or exactly one. A fixture with two eligible types verifies that multiple
  links to one object count once, the wrong relation or endpoint type does
  not count, and two distinct eligible objects fail the exactly-one rule.
- [ ] A misspelled object type, relation type, or attribute ID fails at the
  rule configuration rather than silently selecting no records.
- [ ] Changing the input to violate a rule is detected by `check` and blocks
  publication on refresh, even if a previously published index passes.
- [ ] The rule reference explains selection and each supported check with
  passing and failing examples. It includes a reproducible measurement of rule
  evaluation on the larger index fixture, separate from loading and joining.
