---
{
  "id": "T-a0d55cad",
  "kind": "task",
  "title": "Review the reqif-md adapter",
  "status": "backlog",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Review the reqif-md adapter

Review which Markdown fences can author requirements and how their diagnostics map back to the original document.

## Scope

Compare `reqif-md/src/lib.rs`, its fence tests and the Markdown guide. Exercise closed, unclosed, nested and ordinary code fences, named profiles, and a multiline body with Unicode before a diagnostic.

## Acceptance criteria

- [ ] The review records which fences qualify and whether source mapping survives extraction; confirmed discrepancies have scoped follow-ups.
