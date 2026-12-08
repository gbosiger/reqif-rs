---
{
  "id": "T-0fbbd9ef",
  "kind": "task",
  "title": "Review the reqif-rust adapter",
  "status": "backlog",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Review the reqif-rust adapter

Review the Rust author's lexical contract and the parser integration used to enforce it.

## Scope

Trace `lib.rs` and `compact.rs` through Rustdoc, project attributes, deferred profile errors and lexical locators. Check supported item sites against the docs and tests. Assess dependency overlap and native token mapping only where it affects support or maintenance.

## Acceptance criteria

- [ ] The review gives verified examples of attachment, ignored sites and original diagnostics, and files bounded follow-ups for concrete defects.
