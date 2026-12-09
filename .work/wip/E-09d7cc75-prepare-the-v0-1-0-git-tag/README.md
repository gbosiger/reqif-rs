---
{
  "id": "E-09d7cc75",
  "kind": "epic",
  "title": "Prepare the v0.1.0 Git tag",
  "status": "wip",
  "parent": null,
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "release/0.1.0",
  "base_branch": "master"
}
---
# Prepare the v0.1.0 Git tag

A downstream user should be able to pin the first public repository version to
one Git tag and reproduce its verified behavior.

## Scope and delivery

Combine the reviewed baseline, core, exchange and authoring changes in one
candidate. Distribute this version by Git tag. The owner chose
MIT OR Apache-2.0 for project-owned code and will change repository visibility.

## Acceptance criteria

- [x] A clean checkout of the candidate passes the workspace checks on stable Rust and the supported minimum.
- [ ] The tag points to the verified commit with applicable third-party notices and the owner's project-license decision recorded.

The combined release worktree passed locked workspace tests on stable and
Rust 1.91.0, formatting, Clippy, Rustdoc and mdBook. An install pinned to
candidate commit `8ed005e` fetched from GitHub on Rust 1.91.0, reported version
0.1.0, and validated all four demo roots. Workspace tests were rerun after
adding license metadata.
