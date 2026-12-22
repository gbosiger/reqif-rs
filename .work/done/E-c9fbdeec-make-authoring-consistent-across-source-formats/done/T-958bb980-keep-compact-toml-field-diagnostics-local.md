---
{
  "id": "T-958bb980",
  "kind": "task",
  "title": "Keep compact TOML field diagnostics local",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Keep compact TOML field diagnostics local

A compact TOML author needs diagnostics to identify the invalid declaration
element or field, without scanning the entire array or table for the mistake.

## Scope

T-626e63ff found that `datatype = [{kind='string', id='DT'}, 9]`
reports the whole array and that `alternative_id.typo='x'` reports the
parent `alternative_id` span. Use the existing parser element span and
the child field's span in the shared compact resolver.
The YAML equivalent also reported the whole sequence (`19..46`) instead
of `9` (`44..45`). Apply the corresponding fix to YAML sequences.

## Acceptance criteria

- [x] An invalid element in a compact TOML declaration array or YAML sequence
  reports the original bytes of the element.
- [x] An unknown `alternative_id` field reports the original bytes of the
  field's value, like other compact unknown-field diagnostics.

All three reproducers failed on the previous implementation and now point to
the exact value. Shared `alternative_id` handling applies to ordinary declarations,
enumeration literals and hierarchy nodes, including other compact adapters.
Locked tests passed across core, TOML, YAML, Markdown and Rust, along with
scoped formatting, Clippy and documentation checks.

## Handoff

Independent review confirmed all three original reproducers and found
that Saphyr reports empty block-scalar spans at the next field or element.
The YAML adapter now recovers the block header span when the parser
returns a zero-width block scalar span. Tests cover sequence entries,
unknown `alternative_id` fields, embedded UTF-8 input, CRLF and
header-like comment text.

Follow-up independent review verified literal and folded headers, quoted
and explicit keys, nested sequences, enumeration literals, hierarchy and
embedded YAML. All 72 targeted tests and the TOML doctest passed.


## Acceptance record

2026-12-22T16:41:32+00:00 — agent: Follow-up independent review confirmed exact scalar and block-header spans in TOML and YAML, including UTF-8/CRLF embedded cases; 72 tests and a doctest passed.
