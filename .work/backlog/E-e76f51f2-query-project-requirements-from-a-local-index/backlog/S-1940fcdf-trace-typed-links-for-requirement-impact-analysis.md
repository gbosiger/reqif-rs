---
{
  "id": "S-1940fcdf",
  "kind": "story",
  "title": "Trace typed links for requirement impact analysis",
  "status": "backlog",
  "parent": "E-e76f51f2",
  "depends_on": [
    "S-0c7930f5"
  ],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Trace typed links for requirement impact analysis

A developer changing a requirement wants to see other records that depend on
it through selected relations, with enough information to explain why each
candidate is affected.

## Behavior

Starting at a requirement, follow links of the caller's chosen type and
direction through other requirements. Different projects give relation types
different meanings, so the query takes type IDs rather than assuming a
universal definition of dependency.

## Acceptance criteria

- [ ] A directed multi-hop query returns reachable records with an explaining
  path of relation IDs and types. In a fixture with mixed link types, traversal
  follows only the requested types and direction.
- [ ] In a fixture with a cycle and multiple paths to the same record, results
  terminate, deduplicate records, and return a deterministic path. A depth or
  result limit that leaves results unvisited is reported as incomplete.
