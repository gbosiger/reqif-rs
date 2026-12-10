---
{
  "id": "S-2591e3c2",
  "kind": "story",
  "title": "Validate and exchange a document assembled from multiple packages",
  "status": "done",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Validate and exchange a document assembled from multiple packages

A workspace owner wants one product document to include requirements from explicitly selected member packages and apply their policies.

## Behavior

Build a representative two-package document with a relation across resources. Check and export it using metadata discovery, then change a policy to report an error and retry against the already existing output.

## Acceptance criteria

- [x] The exported document has the selected fragments and resolves the cross-resource relation.
- [x] The policy diagnostic identifies the problem and failed export preserves the previous file.

The CLI integration test builds a fresh two-package workspace with an explicit
include and an included Lua policy. It checks the document, reloads the exported
XML, and verifies the relation type and both endpoints. After the policy reports
an error, it verifies the rule, subject, and original source path and compares
the previous export byte for byte.


## Acceptance record

2026-12-09T16:23:38+00:00 — agent: Independent reviewer verified the metadata relation and included Lua policy, and reran the strengthened regression with a changed XML title before a failed retry.
