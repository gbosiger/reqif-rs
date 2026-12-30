---
{
  "id": "S-8de35c36",
  "kind": "story",
  "title": "Run the full S-Core TOML policy alongside Lua and Python",
  "status": "done",
  "parent": "E-39a95218",
  "depends_on": [
    "S-7ccbb888",
    "S-c2f7ede3"
  ],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Run the full S-Core TOML policy alongside Lua and Python

An S-Core demo maintainer wants to use the generic TOML rule engine during
the normal project check and compare its behavior with the Lua and upstream
Python implementations.

## Behavior

Extend the deterministic demo generator to emit a checked-in TOML policy
from the pinned input. It must account for base options, inferred ID
patterns and part counts, link target expansions (including `ANY` as known
ID patterns), per-endpoint graph predicates, and tag-scoped wording. Keep
the translator in the demo; `reqif-policy` runs ordinary project TOML.
Configure the demo to use its TOML policy by default and document how to
select the existing Lua adapter or run the pinned Python evaluator separately.

## Acceptance criteria

- [x] The generator's `check` verifies the TOML artifact is reproducible and
  accounts for all 331 authored entries and 525 effective cases, with an
  error for unsupported input.
- [x] The normal demo check uses only `rules.toml` and reports the rule,
  subject ID, and original source when a fixture fails.
- [x] Paired fixtures compare violations for field, identifier, link, graph,
  and wording checks across TOML, Lua, and the pinned Python evaluator.
  The results include an unrelated project whose check remains independent.

## Verification

- `cargo run -p s-core-xtask -- check` reproduced all artifacts. The TOML
  covers 331 upstream entries, 525 effective cases, and 22 companion
  required-link count rules. Generator tests reject unknown configuration
  and unsupported operators.
- The pinned `policy_probe.py --cargo-req` compared 1,736 objects and 254
  relations, including each effective field, identifier and link case,
  all five graph checks, and both wording checks. Rule and subject
  multiplicities matched for 1,867 violations per backend. Both CLI paths
  reported the exact original YAML byte range of each diagnostic subject.
- `policy_probe.py --reqif` passed on the exported demo and reported the
  expected single safety violation on an export of the invalid fixture.
  CLI integration checks also found that violation in its Rust source,
  checked the neighboring root independently, and passed the TOML demo
  even with malformed Lua data.
- All four roots checked and indexed successfully; the workspace SQLite
  snapshot passed `PRAGMA integrity_check`. The 276 workspace tests and
  doctests passed on stable Rust and Rust 1.91; strict workspace Clippy,
  rustdoc, mdBook, rustfmt, and Ruff passed.


## Acceptance record

2026-12-30T16:13:13+00:00 — agent: Reviewed generator drift and unsupported input tests, manifest and CLI paths, and pinned three-way matrix: 1,867 matching violations on 1,736 objects; exact YAML byte spans on both CLI paths. Python passed the valid export and reported the expected safety violation on the invalid export. Rust 1.91 and stable suites, Clippy, docs, and workspace check/index passed.
