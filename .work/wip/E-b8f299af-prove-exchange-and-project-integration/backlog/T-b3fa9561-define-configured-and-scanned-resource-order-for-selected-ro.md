---
{
  "id": "T-b3fa9561",
  "kind": "task",
  "title": "Define configured and scanned resource order for selected roots",
  "status": "backlog",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Define configured and scanned resource order for selected roots

Users need deterministic ordering across configured files and discovered Rust sources, including when a file can be reached through both.

## Scope

Selected-root traversal in `crates/cargo-req/src/main.rs` appends a package's scanned sources before visiting includes, while `book/src/workspace-discovery.md` describes scans after configured files. Reproduce the ordering with a root and one include. Examine canonical deduplication, diagnostic order and source-hierarchy ownership before choosing which behavior to preserve.

## Acceptance criteria

- [ ] A regression test pins the selected ordering and deduplication behavior for a multi-package root.
- [ ] The guide and the CLI agree about ordering.
