---
{
  "id": "T-175dbcba",
  "kind": "task",
  "title": "Keep precise spans for deferred Rust profile errors",
  "status": "backlog",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Keep precise spans for deferred Rust profile errors

A Rust author needs a registered profile error to point to the offending
token or target, even though selection happens after loading.

## Scope

T-0fbbd9ef found whole-attribute spans for a malformed target token, a missing
target in a multi-target annotation and duplicate targets. Preserve the parser
error span and each target span through compact resolution. Keep unrelated
unregistered candidates, including their syntax errors, ignored.

## Acceptance criteria

- [ ] A syntax error from a selected Rust annotation or declaration profile
  points to the original token when available; the same unselected candidate
  still contributes no diagnostic.
- [ ] Missing and duplicate annotation targets point to their own original
  string literals without changing generated links for valid targets.
