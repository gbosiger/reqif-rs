---
{
  "id": "T-8e6c3034",
  "kind": "task",
  "title": "Prepare the v0.1.1 Rustdoc patch release",
  "status": "done",
  "parent": "E-09d7cc75",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "fix/rustdoc-source-spans",
  "base_branch": "release/0.1.0"
}
---
# Prepare the v0.1.1 Rustdoc patch release

A Git-based user needs a new tag for the Rustdoc source-span fix, with matching
Cargo package versions.

## Scope

Set the product versions to 0.1.1 and update the CLI and library quickstarts.
Verify the locked workspace and land the patch through a GitHub pull request.
The release is a Git tag; preserve the existing v0.1.0 tag.

## Acceptance criteria

- [x] The library and CLI manifests report 0.1.1 and their quickstarts use the matching Git tag.
- [x] The locked workspace builds and tests with the version and lockfile updates.

Locked Cargo metadata on Rust 1.91 reported 0.1.1 for all eight product
crates. The lockfile changes only versions of local packages. The workspace
passed locked tests on stable and Rust 1.91, formatting, Clippy, Rustdoc and
mdBook. The CLI reports `cargo req 0.1.1`.


## Acceptance record

2026-12-10T15:27:12+00:00 — agent: Independent reviewer checked all eight product crate versions, confirmed no external lockfile churn, and verified the quickstarts and unchanged v0.1.0 tag. Locked workspace passed on stable and Rust 1.91; CLI reported 0.1.1.
