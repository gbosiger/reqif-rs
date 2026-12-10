---
{
  "id": "T-1e276878",
  "kind": "task",
  "title": "Stage all root exports before publication",
  "status": "done",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Stage all root exports before publication

A workspace user running one export for several roots needs existing output
files preserved if the command encounters a known failure before publication.

## Scope

T-c4b55727 reproduced a later root's XML serialization error and output alias
after an earlier root's existing file had already been replaced. Validate
destinations and finish flushing all staged XML files before persisting any of
them. Keep per-file atomic replacement; publishing multiple files is not an
atomic transaction if a rename fails.

## Acceptance criteria

- [x] An invalid XML value in a later root leaves all earlier existing output
  files intact and leaves no temporary files.
- [x] A later output that aliases an input or policy is rejected before any
  output files are changed. Successful multi-root publication still writes one
  file per root.

The two failure regressions reproduced earlier output replacement before the
fix. Both pass now, as does the successful multi-root control. All 26 CLI
tests passed, along with formatting, Clippy and mdBook. Each flushed file is
closed during staging, so publication does not keep a descriptor open per root.
An external workspace exported 40 roots with `--jobs 1` and `ulimit -n 24`.
As a publication-failure control, using a directory at `z.reqif` caused the
second persistence to fail after `a.reqif` was replaced, and no staging files
remained. This is the documented per-file atomicity limit.

Locked workspace tests passed on stable and Rust 1.91, with strict Clippy,
formatting, Rustdoc and mdBook. A fresh two-root workspace preserved the
sentinels on both late failures, then produced two XML files that validated
against the pinned RMF schema mirror after correcting the inputs.

Independent review passed all 26 CLI tests and verified that a forced flush
failure (`EFBIG`) and a cross-root policy symlink alias preserve existing
files and clean up temporary files. In a three-root publication with a
forced second persistence failure, the first file updated, the third stayed
unchanged, and both failed and pending staging files were cleaned up.


## Acceptance record

2026-12-10T21:48:35+00:00 — agent: Independent review passed all 26 CLI tests and verified failure before publication for a later serialization error, forced flush failure and policy symlink alias; forced persist failure matched documented per-file atomicity. Stable and Rust 1.91 workspace checks passed.
