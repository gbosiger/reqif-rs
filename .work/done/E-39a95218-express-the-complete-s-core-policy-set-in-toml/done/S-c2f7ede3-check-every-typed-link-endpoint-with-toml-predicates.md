---
{
  "id": "S-c2f7ede3",
  "kind": "story",
  "title": "Check every typed link endpoint with TOML predicates",
  "status": "done",
  "parent": "E-39a95218",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Check every typed link endpoint with TOML predicates

A tracing policy author wants to check every target of a typed relation,
including when one permitted and one disallowed target are linked.

## Behavior

Select subject types and optionally qualify them with attribute or identifier
predicates. For the selected direction and exact relation type, apply a
predicate to each related object independently. Support native comparisons,
literal substring checks on IDs, ID patterns, and Boolean `all`, `any`, and
negation. Preserve the distinction between an ID pattern and the resolved
endpoint's actual type. Empty edges pass an all-endpoints rule; mandatory
links still need a separate count. Unresolved ReqIF references fail join.

## Acceptance criteria

- [x] A mixed valid/invalid target list reports the disallowed endpoint by
  identity and source, even though a minimum-one eligible count would pass.
- [x] Tests demonstrate compound subject/endpoint conditions, ID matching
  independently of resolved type, empty edges, and a linked object missing
  a field required by its predicate.
- [x] The documented rule operations can represent all five pinned S-Core
  graph checks using only project data and shared predicates.

## Verification

The generic graph fixture passes a distinct endpoint count while failing
two endpoint predicates. It includes a test and a review that both match
an ID pattern, an edge of another relation type, a subject excluded by its
condition, an unlinked subject, and a missing endpoint field that yields a
separate diagnostic on the endpoint. The original CLI tests and all three
policy value tests passed on Rust 1.91; strict Clippy passed. `when` and
`require.every` can express the pinned equality, inequality, conjunction,
disjunction, and ID substring rules; S-8de35c36 verifies their actual conversion.


## Acceptance record

2026-12-30T15:57:07+00:00 — agent: Verified generic per-endpoint checking on mixed targets, ID pattern independent of object type, compound subject and endpoint predicates, zero links, distinct count compatibility, and separate missing-field diagnostics and locations. CLI and policy-value tests and strict Clippy passed.
