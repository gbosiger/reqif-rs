---
{
  "id": "T-083646e8",
  "kind": "task",
  "title": "Accept the standard XML schema-location hint",
  "status": "backlog",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Accept the standard XML schema-location hint

Imported ReqIF can carry a standard XML Schema instance hint without adding any ReqIF model data.

## Scope

A hand-authored document with root `xsi:schemaLocation` passed the OMG XSD but was rejected as an unknown attribute by `reqif-xml/src/lib.rs`. Handle this specific root attribute by expanded XML name, without loading the location or changing unrelated attribute checks.

## Acceptance criteria

- [ ] A schema-valid import carrying the hint joins successfully without any file or network access for the hint.
- [ ] Wrong-namespace, misplaced or unknown attributes retain the documented strict behavior.
