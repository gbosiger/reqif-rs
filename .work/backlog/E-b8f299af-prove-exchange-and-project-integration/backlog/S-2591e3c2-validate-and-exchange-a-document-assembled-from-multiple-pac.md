---
{
  "id": "S-2591e3c2",
  "kind": "story",
  "title": "Validate and exchange a document assembled from multiple packages",
  "status": "backlog",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Validate and exchange a document assembled from multiple packages

A workspace owner wants one product document to include requirements from explicitly selected member packages and apply their policies.

## Behavior

Build a representative two-package document with a relation across resources. Check and export it using metadata discovery, then change a policy to report an error and retry against the already existing output.

## Acceptance criteria

- [ ] The exported document has the selected fragments and resolves the cross-resource relation.
- [ ] The policy diagnostic identifies the problem and failed export preserves the previous file.
