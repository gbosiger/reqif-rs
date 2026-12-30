---
{
  "id": "S-c2f7ede3",
  "kind": "story",
  "title": "Check every typed link endpoint with TOML predicates",
  "status": "backlog",
  "parent": "E-39a95218",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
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

- [ ] A mixed valid/invalid target list reports the disallowed endpoint by
  identity and source, even though a minimum-one eligible count would pass.
- [ ] Tests demonstrate compound subject/endpoint conditions, ID matching
  independently of resolved type, empty edges, and a linked object missing
  a field required by its predicate.
- [ ] The documented rule operations can represent all five pinned S-Core
  graph checks using only project data and shared predicates.
