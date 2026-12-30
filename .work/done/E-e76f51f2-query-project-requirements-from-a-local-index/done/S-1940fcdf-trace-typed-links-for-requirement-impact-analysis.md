---
{
  "id": "S-1940fcdf",
  "kind": "story",
  "title": "Trace typed links for requirement impact analysis",
  "status": "done",
  "parent": "E-e76f51f2",
  "depends_on": [
    "S-0c7930f5"
  ],
  "implementer": "agent",
  "reviewer": "agent",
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

- [x] A directed multi-hop query returns reachable records with an explaining
  path of relation IDs and types. In a fixture with mixed link types, traversal
  follows only the requested types and direction.
- [x] In a fixture with a cycle and multiple paths to the same record, results
  terminate, deduplicate records, and return a deterministic path. A depth or
  result limit that leaves results unvisited is reported as incomplete.

## Verification

The CLI test `index_impact_chooses_shortest_paths_and_reports_only_incomplete_bounds`
builds an index from a fixture with parallel and converging edges, a cycle,
and two link types. It compares the ordered relation path, both directions,
repeatable types, and result/depth limits that do or do not omit a new object.
The [CLI reference](../../../../book/src/reference/cli.md#impact-traversal)
documents breadth-first ordering, tie-breaks and the completion markers.


## Acceptance record

2026-12-30T13:49:24+00:00 — agent: CLI fixture verified shortest deterministic paths, cycle and parallel-link deduplication, directional and type filtering, and exact versus truncated bounds. The 19,000-object mixed fixture followed seven distinct objects around an eight-object ring and correctly reported a two-hop boundary. All 33 CLI tests and strict Clippy passed.
