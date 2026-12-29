---
{
  "id": "E-09d7cc75",
  "kind": "epic",
  "title": "Prepare the v0.1.0 Git tag",
  "status": "done",
  "parent": null,
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "release/0.1.0",
  "base_branch": "master"
}
---
# Prepare the v0.1.0 Git tag

A downstream user should be able to pin the first released version to
one Git tag and reproduce its verified behavior.

## Scope and delivery

Combine the reviewed baseline, core, exchange and authoring changes in one
candidate. Distribute this version by Git tag. The owner chose
MIT OR Apache-2.0 for project-owned code and will change repository visibility.

## Acceptance criteria

- [x] A clean checkout of the candidate passes the workspace checks on stable Rust and the supported minimum.
- [x] The tag points to the verified commit with applicable third-party notices and the owner's project-license decision recorded.

The combined release worktree passed locked workspace tests on stable and
Rust 1.91.0, formatting, Clippy, Rustdoc and mdBook. An install pinned to
candidate commit `8ed005e` fetched from GitHub on Rust 1.91.0, reported version
0.1.0, and validated all four demo roots. Workspace tests were rerun after
adding license metadata.

`v0.1.0` points to `7007fc8`, whose source includes the project MIT and Apache
license texts and separate S-Core, Worktree Tickets, and Rust skill licenses.
The S-Core notice and upstream license were verified in T-1ec23708, and
T-86c45927 records the owner's license choice and Git-tag distribution.
At closeout the exact Git tag installed on Rust 1.91 with `--locked`,
reported `cargo req 0.1.0`, and checked the guide's minimal document.
Follow-up patch tags and their accepted records are retained in this epic.
The repo is private at closeout; the owner retains the visibility decision.


## Acceptance record

2026-12-29T12:19:23+00:00 — agent: Independent review confirmed the published v0.1.0 at 7007fc8 has the same tree as the passing original stable/MSRV CI run and preserves both project licenses and pinned third-party notices. The exact locked tag installed and checked the guide input on Rust 1.91; repository visibility remains owner-controlled.
