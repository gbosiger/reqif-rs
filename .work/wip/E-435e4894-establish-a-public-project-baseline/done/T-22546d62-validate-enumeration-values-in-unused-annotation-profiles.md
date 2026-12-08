---
{
  "id": "T-22546d62",
  "kind": "task",
  "title": "Validate enumeration values in unused annotation profiles",
  "status": "done",
  "parent": "E-435e4894",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Validate enumeration values in unused annotation profiles

A project author should get the same configuration diagnostics before and after the first use of an annotation profile. The public guide already promises validation of unused profiles.

## Scope

Confirmed through public TOML loading and `Store::join`: unused profile enumeration selections with unknown, foreign, repeated or too many literals succeed. The synthetic resources in `reqif-core/src/authoring.rs` validate scalar and XHTML data but do not reach the ordinary join's enumeration-reference checks in `store.rs`. Reuse the normal selection rules and preserve the original diagnostic locations.

## Acceptance criteria

- [x] Unused object and relation annotation values reject unknown, foreign, repeated and over-limit enumeration selections like ordinary values.
- [x] A valid unused profile, including a reference across resources, contributes no synthetic nodes; invalid input identifies the original resource and array entry.

## Verification

The implementer reproduced the failure with a new test covering object and
relation profiles. After sharing selection rules with ordinary enumeration
values, that test passed. The `reqif-core`, `reqif-toml`, `reqif-xml` and
`reqif-lua` suites passed, along with focused formatting and core Clippy.


## Acceptance record

2026-12-08T20:46:18+00:00 — agent: Independent reviewer verified both unused profile value paths, cross-resource datatype membership and diagnostic spans, and confirmed no synthetic nodes. Six focused core, TOML and XML enum tests passed, including ordinary selections and defaults.
