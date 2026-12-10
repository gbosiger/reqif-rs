---
{
  "id": "T-c4b55727",
  "kind": "task",
  "title": "Review cargo-req discovery and export contracts",
  "status": "backlog",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Review cargo-req discovery and export contracts

Review `cargo-req` as the normal entry point for an external Cargo workspace.

## Scope

Trace explicit inputs, metadata root/include ordering, source discovery, policy selection and output handling through `main.rs` and the CLI tests. Compare output and failure behavior with the CLI and workspace-discovery guides, including pre-existing output and path aliases.

## Acceptance criteria

- [ ] The review records which behaviors are stable enough to document, with reproducible checks and scoped tickets for concrete gaps.
