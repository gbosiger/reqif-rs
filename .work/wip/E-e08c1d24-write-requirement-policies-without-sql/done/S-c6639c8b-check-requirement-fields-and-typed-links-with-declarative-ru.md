---
{
  "id": "S-c6639c8b",
  "kind": "story",
  "title": "Check requirement fields and typed links with declarative rules",
  "status": "done",
  "parent": "E-e08c1d24",
  "depends_on": [
    "T-d8a98ff5",
    "T-4363953e"
  ],
  "implementer": "agent",
  "reviewer": "agent",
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

- [x] The translated demo agrees with the existing Lua rules for valid data
  and for a missing or incorrect explicit status or missing verification
  link. A failed rule identifies the rule, subject ID, and original source
  location where available.
- [x] A single count rule can require one or more eligible related objects
  or exactly one. A fixture with two eligible types verifies that multiple
  links to one object count once, the wrong relation or endpoint type does
  not count, and two distinct eligible objects fail the exactly-one rule.
- [x] A misspelled object type, relation type, or attribute ID fails at the
  rule configuration rather than silently selecting no records.
- [x] Changing the input to violate a rule is detected by `check` and blocks
  publication on refresh, even if a previously published index passes.
- [x] The rule reference explains selection and each supported check with
  passing and failing examples. It includes a reproducible measurement of rule
  evaluation on the larger index fixture, separate from loading and joining.

## Verification

The [rule reference](../../../../book/src/reference/policies.md) documents
`policies = [{ rules = "rules.toml" }]`, exact selection, native equality,
presence and distinct endpoint counts. `reqif-policy` evaluates the same
joined store as the CLI; it resolves rule identifiers before evaluating
any objects, groups subjects by type, and collects relevant typed edges in
one pass. Lua scripts and rule files retain their configured order.

The CLI tests compare both forms of the demo against valid, missing-status,
wrong-status, and missing-verifier documents. The bad source blocks an
index rebuild while leaving the existing snapshot byte-identical.
Additional cases cover warning severity, wrong IDs, two eligible types,
duplicate links, and wrong edge/endpoint types. The native equality test
covers all seven value families and verifies that a default is not an
explicit value, while explicit `false` and `0` are present.

The [release benchmark](../../../../tools/bench-source-store/README.md#declarative-rule-evaluation-s-c6639c8b)
measured a 15.34 ms median for two rules on a joined 19,000-object document,
separately from source loading and joining. All 273 workspace tests and
doctests passed on Rust 1.91. Strict Clippy, Rustdoc and mdBook passed.
The pinned S-Core paired report remained byte-identical.


## Acceptance record

2026-12-30T14:03:36+00:00 — agent: Verified both Lua conversions against passing and failing documents, typed distinct endpoint counts, bad configuration, native explicit-value semantics and atomic refresh on policy failure. Both toolchains passed 273 tests/doctests, and the 19,000-object rule benchmark measured 15.34 ms median. The S-Core paired report remained byte-identical.
