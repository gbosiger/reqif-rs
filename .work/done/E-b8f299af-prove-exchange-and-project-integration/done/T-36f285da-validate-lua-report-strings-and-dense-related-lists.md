---
{
  "id": "T-36f285da",
  "kind": "task",
  "title": "Validate Lua report strings and dense related lists",
  "status": "done",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Validate Lua report strings and dense related lists

A policy author needs malformed diagnostic records rejected with a field error.
Today a sparse `report.related` can silently lose entries, and a numeric
`rule` or `message` can be accepted through implicit string conversion.

## Scope

Enforce the report shape at the API boundary. Required text fields take
nonempty Lua strings, and related sequences must contain exactly the integer
indices `1..n`. Keep the existing single-ID shorthand, snapshot identifiers,
canonical lookup, and dense/empty array handling. Leave query filters unchanged.

## Acceptance criteria

- [x] Sparse or non-array `related` tables return an error before a report is
  added. Dense tables retain all locations in order.
- [x] Numeric `rule` and `message` values return field errors; existing valid
  reports retain their severity, text and canonical locations.

The policy tests reproduced both bugs before the fix. Tests now exercise
multiple gap positions, non-array keys, a metatable-backed missing entry,
diagnostic atomicity, dense order and strict string fields. A CLI probe
rejected numeric text and sparse arrays separately; valid reports produced
byte-for-byte identical diagnostics, including numeric-looking strings and
canonical related locations. Locked workspace tests passed on stable and Rust
1.91, with strict Clippy, formatting, Rustdoc and mdBook.

Independent review passed all 11 policy tests. Additional checks verified
that related-array membership uses the table's own entries; dense order,
duplicate references, Unicode, and canonical locations remain intact.
Invalid UTF-8 is rejected.


## Acceptance record

2026-12-10T22:33:25+00:00 — agent: Independent review passed all 11 policy tests and checked raw array membership, strict UTF-8 strings, diagnostic order and canonical provenance. Workspace checks passed on stable and Rust 1.91.
