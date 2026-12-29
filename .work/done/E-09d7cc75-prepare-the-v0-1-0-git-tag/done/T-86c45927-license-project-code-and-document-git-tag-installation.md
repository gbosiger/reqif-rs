---
{
  "id": "T-86c45927",
  "kind": "task",
  "title": "License project code and document Git tag installation",
  "status": "done",
  "parent": "E-09d7cc75",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# License project code and document Git tag installation

Apply the owner's chosen MIT OR Apache-2.0 license to project-owned code and
document installing or depending on the tagged version through Cargo.

## Scope

Add root license texts, library and CLI metadata, and Git tag examples.
Preserve the S-Core, toolkit, and Rust skill attributions and their respective
licenses. The owner will change repository visibility separately.

## Acceptance criteria

- [x] Users can identify the project's dual license, find both texts, and distinguish vendored material with separate terms.
- [x] Both Git tag workflows use `v0.1.0`, matching the Cargo package versions.

The root README links both license texts and each vendored component's
separate terms. Locked Cargo metadata reported version 0.1.0 and
`MIT OR Apache-2.0` for all eight product crates. mdBook built with the Git
tag examples for downstream libraries and the CLI.


## Acceptance record

2026-12-09T21:49:36+00:00 — agent: Independent reviewer verified the standard texts, copyright, vendored license scope, all eight product crate versions and license metadata, and the Cargo Git tag examples. Stable and Rust 1.91 locked tests passed after license metadata.
