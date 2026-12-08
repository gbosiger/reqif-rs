---
{
  "id": "T-54e27755",
  "kind": "task",
  "title": "Replace the yanked lockfile dependency",
  "status": "done",
  "parent": "E-435e4894",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Replace the yanked lockfile dependency

Remove the yanked transitive dependency that makes the locked checkout install warn.

## Scope

Update only `pin-project-lite` in `Cargo.lock`. The audit found the locked 0.2.17 yanked; the registry now offers unyanked 0.2.19 with a declared Rust 1.37 floor. Keep the existing package ranges and verify the workspace's actual Rust 1.91 floor.

## Acceptance criteria

- [x] The lockfile replaces yanked `pin-project-lite` without unrelated dependency updates.
- [x] Locked dependency resolution and workspace tests still pass at the minimum Rust version.

## Verification

`cargo update -p pin-project-lite --precise 0.2.19` changed only the locked
version and checksum. Rust 1.91.0 passed locked workspace tests and locked
Linux-target dependency resolution; stable tests and Clippy also passed.


## Acceptance record

2026-12-08T20:46:52+00:00 — agent: Independent reviewer verified the single lockfile update and the checksum and yank status from the registry index. Rust 1.91 and stable locked workspace tests passed with the updated lockfile.
