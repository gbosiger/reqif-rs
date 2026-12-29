---
{
  "id": "T-d84b6169",
  "kind": "task",
  "title": "Prepare the v0.1.2 exchange patch release",
  "status": "done",
  "parent": "E-09d7cc75",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "release/0.1.2",
  "base_branch": "master"
}
---
# Prepare the v0.1.2 exchange patch release

A downstream user needs a Git tag for the reviewed XML, CLI, and Lua fixes
merged in PR #3.

## Scope

Set the product versions to 0.1.2, refresh the lockfile and Git quickstarts,
and verify the candidate for publication from `master`. Preserve existing tags.
The release is distributed by Git tag.

Worktree Tickets initially rejected the exchange epic's archive because the
GitHub merge also deleted the old WIP paths relative to its first parent.
Commits `719b898` and `1f73ab0` restored the accepted snapshot from `289b8f3`
byte-for-byte and re-archived it in a descendant of the merge. The pair has
no net tree changes and leaves prior history intact. Carry both commits into
`master` so the accepted records remain reachable.

## Acceptance criteria

- [x] All product manifests and Git quickstarts use 0.1.2, and the locked
  workspace passes on stable and the supported minimum Rust.
- [x] The exchange epic and its child tickets resolve as accepted archives.

Locked workspace tests passed on stable and Rust 1.91, along with formatting,
strict Clippy, Rustdoc and mdBook. Cargo metadata reports 0.1.2 for all eight
product crates; the lockfile changes only versions of workspace packages.
The CLI reported `cargo req 0.1.2` and validated all four demos.
A scratch merge commit based on PR #3 made all 16 exchange records readable
through `work show` and allowed a new ticket to be created.

Independent review verified all product versions, the tag-pinned examples,
the unchanged published tags, and the archive repair. The four demo exports
also passed the pinned Eclipse RMF schema check. The release PR must preserve
the history-repair commits so the repaired archive remains reachable.


## Acceptance record

2026-12-11T08:27:11+00:00 — agent: Independent review verified all product versions, Git quickstarts, unchanged older tags and archive recovery. Stable and Rust 1.91 workspace checks passed; CLI reported 0.1.2 and all four demo exports validated.
