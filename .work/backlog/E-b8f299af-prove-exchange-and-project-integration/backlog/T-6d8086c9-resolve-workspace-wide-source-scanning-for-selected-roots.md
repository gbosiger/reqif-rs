---
{
  "id": "T-6d8086c9",
  "kind": "task",
  "title": "Resolve workspace-wide source scanning for selected roots",
  "status": "backlog",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Resolve workspace-wide source scanning for selected roots

A workspace owner enables Rust source scanning once and expects root and included packages to follow the documented setting.

## Scope

`crates/cargo-req/src/main.rs` applies `workspace_req.sources` in the legacy aggregate but does not pass it to selected-root traversal. Reproduce in a small workspace with a root, an included package, and an unrelated package; compare the source-scanning contract in `AGENTS.md` and the book.

Confirmed during baseline review: with workspace `sources = true`, a root
specification that references a requirement from an included member's
`src/lib.rs` fails with `missing SpecObject reference "REQ-1"`. Adding
`sources = true` to that included member's package metadata alone makes the
same document pass with two resources and one object.

## Acceptance criteria

- [ ] A CLI regression test establishes what workspace-level scanning enables in the selected document while the unrelated package stays out.
- [ ] Package flags, workspace flags and the documented precedence agree.
