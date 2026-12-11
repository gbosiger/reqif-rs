---
{
  "id": "T-083646e8",
  "kind": "task",
  "title": "Accept the standard XML schema-location hint",
  "status": "done",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Accept the standard XML schema-location hint

Imported ReqIF can carry a standard XML Schema instance hint without adding any ReqIF model data.

## Scope

A hand-authored document with root `xsi:schemaLocation` passed the OMG XSD but was rejected as an unknown attribute by `reqif-xml/src/lib.rs`. Handle this specific root attribute by expanded XML name, without loading the location or changing unrelated attribute checks.

## Acceptance criteria

- [x] A schema-valid import carrying the hint joins successfully without any file or network access for the hint.
- [x] Wrong-namespace, misplaced or unknown attributes retain the documented strict behavior.

The regression failed before the change. The importer skips the expanded
attribute name only on the root. All 23 XML tests passed; the independent
reviewer also verified that file and HTTP hint values do not change output.


## Acceptance record

2026-12-09T11:00:21+00:00 — agent: Independent reviewer verified expanded-name and root-only acceptance, strict other attributes, no location retrieval, and export equivalence with file and HTTP hints. All 23 XML tests passed.
