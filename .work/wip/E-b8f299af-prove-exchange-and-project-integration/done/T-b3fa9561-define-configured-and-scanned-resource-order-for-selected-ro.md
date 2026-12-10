---
{
  "id": "T-b3fa9561",
  "kind": "task",
  "title": "Define configured and scanned resource order for selected roots",
  "status": "done",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Define configured and scanned resource order for selected roots

Users need deterministic ordering across configured files and discovered Rust sources, including when a file can be reached through both.

## Scope

Selected-root traversal in `crates/cargo-req/src/main.rs` appends a package's scanned sources before visiting includes, while `book/src/workspace-discovery.md` describes scans after configured files. Reproduce the ordering with a root and one include. Examine canonical deduplication, diagnostic order and source-hierarchy ownership before choosing which behavior to preserve.

## Acceptance criteria

- [x] A regression test pins the selected ordering and deduplication behavior for a multi-package root.
- [x] The guide and the CLI agree about ordering.

The new test failed on the old interleaved order. Configured files now keep
package traversal order, then scanned paths are sorted lexically and appended
across the selected document. Canonical duplicates keep the first occurrence:
the test explicitly lists a file from another package using a different path
spelling, and verifies that the scan contributes no duplicate. All CLI tests,
Clippy, formatting and mdBook passed.


## Acceptance record

2026-12-09T16:23:38+00:00 — agent: Independent review confirmed configured traversal order, global lexical scan order, canonical first occurrence and ownership and passed all 22 CLI tests.
