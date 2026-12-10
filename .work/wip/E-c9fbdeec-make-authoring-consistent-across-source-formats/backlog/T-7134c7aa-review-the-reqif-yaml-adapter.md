---
{
  "id": "T-7134c7aa",
  "kind": "task",
  "title": "Review the reqif-yaml adapter",
  "status": "backlog",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Review the reqif-yaml adapter

Review whether the YAML frontend enforces the restricted authoring language consistently.

## Scope

Trace parser events, scalar classification and original spans in `reqif-yaml/src/lib.rs`. Compare what the guide promises about ambiguous scalars, duplicate keys and unsupported YAML forms. Cover standalone and embedded input with UTF-8 positions.

Preliminary observation: a standalone UTF-8 BOM before an otherwise valid
`reqif:` mapping fails the single-root check. A BOM before `%YAML 1.2` still
fails, but reports multiple documents instead of the normal directive error.
Decide whether standalone BOM support belongs in the restricted profile and
exercise the same distinction for embedded fragments.

## Acceptance criteria

- [ ] The review records supported/rejected cases with original positions and files tickets for confirmed discrepancies.
