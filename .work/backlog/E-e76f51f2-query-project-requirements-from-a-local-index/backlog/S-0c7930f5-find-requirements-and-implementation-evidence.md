---
{
  "id": "S-0c7930f5",
  "kind": "story",
  "title": "Find requirements and implementation evidence",
  "status": "backlog",
  "parent": "E-e76f51f2",
  "depends_on": [
    "T-d8a98ff5"
  ],
  "implementer": null,
  "reviewer": null,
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

- [ ] A read-only query returns the selected document's requirement by exact
  ID, with its readable fields and available original source location.
- [ ] Neighbor lookup filters by relation direction, relation type and neighbor
  object type. On the coverage demo the example returns `IMPL-FN-ADD`, the
  matching relation, and the implementation location, while excluding the test.
- [ ] JSON results have a documented, deterministic shape and ordering, with
  unknown IDs and ambiguous document selection distinguishable from a valid
  empty result. Queries do not run project discovery, load sources, or mutate
  the snapshot.
- [ ] A recorded benchmark reports snapshot build cost and warm lookup cost
  separately on the coverage demo and an existing larger mixed-format fixture.
  Query plans for exact-ID and endpoint lookups show that they use indexes.

Use the [mixed-format benchmark corpus](../../../../tools/bench-source-store/README.md)
from T-9311c65a for the larger case.
