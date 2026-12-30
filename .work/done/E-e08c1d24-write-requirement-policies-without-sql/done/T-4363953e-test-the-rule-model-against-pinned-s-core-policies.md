---
{
  "id": "T-4363953e",
  "kind": "task",
  "title": "Test the rule model against pinned S-Core policies",
  "status": "done",
  "parent": "E-e08c1d24",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Test the rule model against pinned S-Core policies

Use a real project's policies to decide which operations the first
declarative rule model needs, and which policies should remain custom code.
The rule author for S-c6639c8b needs that decision before committing to a
configuration syntax.

## Scope

Use [the generated policy inventory](../../../../examples/s-core-demo/generated/policy.json)
and the [pinned S-Core source](../../../../examples/s-core-demo/upstream/README.md).
The JSON is generated from the metamodel; it is not an executable ReqIF
policy or a complete description of S-Core's Python validation. Use the
pinned implementation and its tests to establish expected behavior for
the selected cases.

Classify required and optional attributes and links, graph predicates, and
wording checks. Use representative pass/fail pairs: a `tool_req` with an
allowed or disallowed `safety` value; a `feat_req` with its required
`satisfied_by` link missing or aimed at an ineligible target; a QM requirement
whose `derived_from` targets include both an allowed and a disallowed value;
and a prohibited word in a title. The mixed-target case distinguishes a
minimum count of matching endpoints from a rule that requires every
endpoint to match.

Record where an apparent mapping changes behavior. For example, the pinned
link validator matches linked identifier patterns derived from the allowed
need types; a ReqIF check on the resolved endpoint type is not automatically
equivalent. Document missing values, empty link sets, and how to identify
the offending object or link. Full metamodel import, exact Sphinx diagnostic
formatting, and full S-Core conformance are outside this task.

## Acceptance criteria

- [x] A coverage note in this ticket classifies the pinned policy families as
  already enforced by the ReqIF model, expressible in proposed rules, candidate
  reusable operations, or custom checks, with expected results for the
  representative cases grounded in the upstream evaluator or tests.
- [x] The note records the selected first-rule operations for S-c6639c8b and
  any deliberate semantic differences from upstream.

## Coverage and behavior

The [probe](../../../../examples/s-core-demo/policy_probe.py) loads the pinned
metamodel through S-Core's own loader and calls its unmodified policy callbacks.
Fixture mappings and a recording logger substitute for a Sphinx build. The
report checks every authored rule path against `policy.json`: 331 authored
entries and 525 effective cases after inherited options, inferred ID patterns,
and default ID part counts. Of the 50 need types, 48 explicitly set `parts`;
the other two use S-Core's default. The 27 link label definitions are metadata,
not additional rules. Tags scope wording checks and prefixes can contribute
ID patterns.

| Policy family | Authored / effective | Assessment |
|---|---:|---|
| Required options | 141 / 235 | Check explicit presence separately from the value predicate. Core already checks the native datatype when a value is supplied; S-Core patterns and presence are additional policy. |
| Optional options | 58 / 156 | Missing values are allowed upstream. An optional text/ID pattern predicate is a reusable extension. |
| ID part counts | 48 / 50 | `check_id_format` counts parts separated by `__`. It checks a different property from the ID regex. Keep it as a custom check unless shared usages justify an identifier-shape rule. |
| Required links | 22 / 22 | A directed typed-link count expresses required presence. Eligibility of every linked ID is a separate condition. |
| Optional links | 55 / 55 | An empty set is allowed. Upstream checks all supplied IDs against the configured patterns; even `ANY` means the patterns of the known need types. |
| Graph checks | 5 / 5 | Each selects subjects and checks every endpoint of one configured relation. Subject and endpoint predicates need equality, inequality, Boolean composition or ID substring checks. Defer these combinations until an explicit per-endpoint rule is available. |
| Wording checks | 2 / 2 | Keep as a separate check family. Upstream splits on whitespace, trims punctuation, lowercases, and can restrict by type tags. It is not a substring test or a model invariant. |

The option probes cover present, missing, blank, and a rejected nonempty
sample where available. Eighteen effective entries use a nonempty-text
pattern and were tested with passing text and missing/blank values. The link
probes cover an empty set, a permitted target, and a mixture of permitted and
ineligible IDs. All five graph rules warn when a bad target is added to a
passing set. An empty relation list emits no warning, but an absent relation
warns on the subject and an unresolved identifier warns on the subject and
names the missing target. In the QM derivation rule, a resolved endpoint
without `safety` generates one warning on that endpoint and one on the
subject naming it. Both wording rules ran, covering all nine forbidden words
and a case outside the tagged content check's scope.

- `tool_req.safety` accepts `QM` and rejects `UNRECOGNIZED`. The installed
  `v0.1.3` CLI passed the original and the mutated requirement on structural
  validation. It also passed probes with invalid title wording, a missing
  `feat_req.satisfied_by` link, an ineligible target, and a mixed QM/ASIL
  `derived_from` set.
- `feat_req.satisfied_by` accepts `feat__probe` and warns on no link or an
  ineligible `tsf__probe` alongside it. The upstream link check uses target
  **ID patterns**, not resolved object types.
- `tool_req__probe` and `tool_req__probe__extra` both match the ID regex; only
  the former has the two required parts. The probe checks the rule separately
  for all 50 types, including both defaults. `v0.1.3` core validation accepts
  the demo's requirement and reference after both are renamed to an ID with
  an extra part.
- The QM `derived_from` rule warns on the ASIL endpoint in a mixed set. The
  separate QM architecture `fulfils` rule has a predicate and explanation that
  disagree: the pinned callback accepts an ASIL target and warns on a QM
  target. Keep the observed behavior and wording discrepancy visible rather
  than deriving a policy from the explanation.

## First rule operations

For S-c6639c8b, select by exact object type and support explicit attribute
presence, native equality, and min/max counts of distinct related objects by
direction, relation type, and eligible endpoint types. Return structured
diagnostics with the subject and source location. These operations cover the
Lua demo and the presence/cardinality portion of S-Core policies. Keep the API
independent of how a TOML file expresses a rule.

Do not treat `0` or `false` as absent or import Python's falsey normalization.
Do not infer endpoint type from an ID prefix. A minimum of eligible endpoints
never substitutes for checking every endpoint. Text/ID patterns and explicit
per-endpoint predicates are the next candidates from this evidence. Specify
regex matching semantics before translating S-Core patterns: the upstream
evaluator uses Python `re.match`. For now, keep wording and unimplemented
graph policies as custom code and keep the Lua workflow available.

## Verification

Reproduce the full report using the commands in
[`examples/s-core-demo/README.md`](../../../../examples/s-core-demo/README.md#probe-the-upstream-policy).
The downloaded metamodel matched the vendored bytes. All 28 upstream tests
in the option, graph, load, and mandatory-regex test modules passed with
`RUNFILES_DIR` set to the upstream checkout, which selects the Bazel log
locations expected by their fixtures. The imported `test_need` fixture
helper was excluded from pytest collection. An initial direct-mode run
gave one location-format mismatch because the mock prefix is rendered
outside Bazel. The policy probe itself uses a recording logger and does not
assert upstream Sphinx logging format.

Fresh virtual environments on Python 3.13 and 3.14 produced byte-identical
reports. Ruff lint and formatting, mdBook, the generator's reproducibility
check, and 265 locked workspace tests and doctests on Rust 1.91 passed.

S-c6639c8b uses the first-rule decision above. This assessment does not
add a ReqIF policy evaluator or establish end-to-end S-Core parity.

## Review fixes

The independent review found that the first inventory treated `parts` as
metadata and did not distinguish an absent graph relation from an empty
list. The probe now executes the part-count rule and covers absent,
unresolved, and missing-attribute graph cases, as described above.
The independent follow-up reconciled the report with all authored entries
and confirmed the graph diagnostics and first-rule decision.


## Acceptance record

2026-12-29T16:47:22+00:00 — agent: Independent follow-up reconciled all 331 authored policy entries and 525 effective cases. It verified all 50 ID-part checks, graph empty/missing/unresolved behavior, the missing-endpoint diagnostic pair, byte-identical Python 3.13 and 3.14 reports, and 28 pinned upstream tests. The reviewer accepted the first-rule decision for S-c6639c8b.
