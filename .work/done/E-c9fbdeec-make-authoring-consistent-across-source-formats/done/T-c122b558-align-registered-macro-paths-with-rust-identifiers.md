---
{
  "id": "T-c122b558",
  "kind": "task",
  "title": "Align registered macro paths with Rust identifiers",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Align registered macro paths with Rust identifiers

A project author needs a registerable spelling for a valid Rust macro path,
including raw identifiers and identifiers with combining marks.

## Scope

T-0fbbd9ef found that `#[r#type(...)]` matched neither accepted configuration
nor the rejected `r#type` spelling, and a valid combining-mark name was
rejected by core's alphabetic/alphanumeric check. Specify a shared path
normalization and validation rule for the collector and configuration.
Only recognize exact syntactic paths; keep imports and macro expansion out of
scope. Reject ineffective registrations for names the collector reserves.
Verify the leading-`::` rule there as well: `#[::reqif_hierarchy(...)]`
currently reaches the unconditional structural parser.

## Acceptance criteria

- [x] Raw, combining-mark, and ordinary qualified Rust identifiers can match
  their registered profiles, with a documented spelling and leading-`::` rule.
- [x] Invalid, duplicate-normalized and reserved bare registrations fail with
  a configuration diagnostic; unrelated qualified names remain selectable.

Rust and named Markdown candidates share the same identifier validation and
matching at join. Case and Unicode spelling remain exact; optional `r#`
prefixes are removed when comparing segments. A Rust use may start with
`::`, but that spelling does not select a structural built-in. Bare reserved
names are rejected in both profile maps, including their raw spellings.
Five focused regressions, the workspace suite, formatting, strict Clippy and
documentation checks passed during implementation.

Independent review confirmed raw and combining-mark names, exact qualified
matching, reserved bare names and original registration spans. The rest
of the targeted suite also passed.


## Acceptance record

2026-12-22T16:32:11+00:00 — agent: Independent review confirmed Rust and Markdown identifier rules, full paths and raw aliases, reserved names and exact registration diagnostics. All 207 focused tests and a TOML doctest passed.
