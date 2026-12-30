---
{
  "id": "S-0c7930f5",
  "kind": "story",
  "title": "Find requirements and implementation evidence",
  "status": "done",
  "parent": "E-e76f51f2",
  "depends_on": [
    "T-d8a98ff5"
  ],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Find requirements and implementation evidence

A developer knows `SWRS-DEMO-ADD` and wants its requirement text and where it
is defined. They also want to navigate to the code cited as its implementation.

## Behavior

Select the document, then look up incoming `TYPE-DEMO-IMPLEMENTS` links to
`SWRS-DEMO-ADD` whose source object has type `TYPE-DEMO-IMPLEMENTATION`. The
separate test link does not count as implementation evidence.

## Acceptance criteria

- [x] A read-only query returns the selected document's requirement by exact
  ID, with its readable fields and available original source location.
- [x] Neighbor lookup filters by relation direction, relation type and neighbor
  object type. On the coverage demo the example returns `IMPL-FN-ADD`, the
  matching relation, and the implementation location, while excluding the test.
- [x] JSON results have a documented, deterministic shape and ordering, with
  unknown IDs and ambiguous document selection distinguishable from a valid
  empty result. Queries do not run project discovery, load sources, or mutate
  the snapshot.
- [x] A recorded benchmark reports snapshot build cost and warm lookup cost
  separately on the coverage demo and an existing larger mixed-format fixture.
  Query plans for exact-ID and endpoint lookups show that they use indexes.

Use the [mixed-format benchmark corpus](../../../../tools/bench-source-store/README.md)
from T-9311c65a for the larger case.

## Verification

The CLI tests use the real coverage demo and a two-scope snapshot. They check
definition-keyed native values, distinct declaration and implementation
coordinates, one-hop filters, unknown and ambiguous selection, version guard,
and stable output from outside the source workspace. The snapshot bytes
remain unchanged. All 32 CLI tests passed; the index/query tests also passed
on Rust 1.91.

The [CLI benchmark](../../../../tools/bench-source-store/README.md#cli-index-and-warm-queries-s-0c7930f5)
separates rebuild and read costs. Its plans use the primary key and endpoint
indexes on both datasets, including the 19,000-object mixed fixture.


## Acceptance record

2026-12-30T13:45:35+00:00 — agent: Verified exact-ID and scoped JSON queries on an existing snapshot, one-hop filters and source locations on the real coverage demo, immutable snapshot bytes, the unknown/ambiguous/error paths, and an indexed query plan on both benchmark datasets. All CLI tests passed.
