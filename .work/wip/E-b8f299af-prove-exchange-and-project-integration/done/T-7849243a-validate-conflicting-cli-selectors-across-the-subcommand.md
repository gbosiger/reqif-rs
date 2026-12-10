---
{
  "id": "T-7849243a",
  "kind": "task",
  "title": "Validate conflicting CLI selectors across the subcommand",
  "status": "done",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Validate conflicting CLI selectors across the subcommand

A CLI caller needs the same selector validation whether options appear before
or after the subcommand. T-c4b55727 reproduced `--package app check --input
doc.toml` succeeding and silently using the explicit input, while the same
options on one side of `check` fail.

## Scope

Validate the merged CLI options in `crates/cargo-req/src/main.rs`, preserving
ordering of valid repeatable arguments and Clap's conflict behavior.

## Acceptance criteria

- [x] `--input`/`--package`, `--input`/`--workspace`, and `--package`/`--workspace`
  produce an argument error in both cross-subcommand placements.
- [x] Repeating valid `--input` and `--package` options across the subcommand
  still retains argument order.

The regression reproduced success for `--input header.toml check --package app`.
After combining selectors and validating before discovery, all six mixed-side
placements return exit status 2 and identify the conflicting flags. Same-side
Clap checks and repeatable ordering tests pass. The CLI book names the exclusion.

Independent review checked 252 conflicting invocations across `check`, `export`,
and `lua`, including `-p`, both argument orders, and placements on either side
of each subcommand. All failed before command execution. Repeated ordering,
help and version controls passed. Locked workspace tests passed on stable and
Rust 1.91.


## Acceptance record

2026-12-10T21:59:03+00:00 — agent: Independent reviewer checked 252 conflicting invocations before discovery across check/export/lua, repeated selector order, help and version; stable and Rust 1.91 workspace checks passed.
