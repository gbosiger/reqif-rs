---
{
  "id": "T-c122b558",
  "kind": "task",
  "title": "Align registered macro paths with Rust identifiers",
  "status": "backlog",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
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

- [ ] Raw, combining-mark, and ordinary qualified Rust identifiers can match
  their registered profiles, with a documented spelling and leading-`::` rule.
- [ ] Invalid, duplicate-normalized and reserved bare registrations fail with
  a configuration diagnostic; unrelated qualified names remain selectable.
