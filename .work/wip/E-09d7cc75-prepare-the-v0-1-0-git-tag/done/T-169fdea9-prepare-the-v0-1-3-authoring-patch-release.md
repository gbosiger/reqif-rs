---
{
  "id": "T-169fdea9",
  "kind": "task",
  "title": "Prepare the v0.1.3 authoring patch release",
  "status": "done",
  "parent": "E-09d7cc75",
  "depends_on": [
    "T-18328cfa",
    "E-c9fbdeec"
  ],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "release/0.1.3",
  "base_branch": "master"
}
---
# Prepare the v0.1.3 authoring patch release

A CLI user or downstream Rust project needs a Git tag for the cross-format
authoring fixes accepted in E-c9fbdeec and merged in PR #5.

## Scope

Update the workspace version, locked workspace package entries, and published
quickstarts. The release includes the licensing and distribution documentation
from T-18328cfa. Preserve existing tags and the readable authoring and exchange
ticket archives. Publish the verified `master` commit as `v0.1.3`, then exercise
both Git workflows against that remote tag. Repository visibility is managed by
the maintainer.

## Acceptance criteria

- [x] All eight product crates and both Git-tag quickstarts identify `0.1.3`.
  The lockfile changes only for the workspace version bump.
- [x] The release candidate passes the locked stable and Rust 1.91 suites and
  validates and exports all four demo documents.
- [x] The candidate retains the source license and attribution files and
  resolves the accepted authoring and exchange ticket archives.

## Verification

Locked Cargo metadata reports `0.1.3` for all eight product crates and
Rust 1.91 as the minimum. The lockfile changes only twelve workspace version
entries. Both Git quickstarts use `v0.1.3`.

All 265 locked workspace tests and doctests passed on stable and Rust 1.91.
Formatting, strict Clippy, Rustdoc and mdBook passed. The CLI reports
`cargo req 0.1.3`. All four demo roots pass `check` and export XML that reimports
and re-exports byte for byte.

Independent review confirmed the version-only lockfile changes and both
quickstarts, matched all 18 authoring and 16 exchange archive records to the
previous `master` tree, and compared the three existing GitHub tags with the
local refs. The project and third-party license files are unchanged from
the audited source in T-18328cfa.


## Acceptance record

2026-12-29T11:18:17+00:00 — agent: Independent review confirmed all product versions, Git quickstarts, workspace-only lockfile changes, unchanged license and older tags, and all 34 archived records. Locked suites passed 265 tests and doctests on stable and Rust 1.91; the four demo exports round-tripped byte for byte.
