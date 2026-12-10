---
{
  "id": "T-7849243a",
  "kind": "task",
  "title": "Validate conflicting CLI selectors across the subcommand",
  "status": "backlog",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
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

- [ ] `--input`/`--package`, `--input`/`--workspace`, and `--package`/`--workspace`
  produce an argument error in both cross-subcommand placements.
- [ ] Repeating valid `--input` and `--package` options across the subcommand
  still retains argument order.
