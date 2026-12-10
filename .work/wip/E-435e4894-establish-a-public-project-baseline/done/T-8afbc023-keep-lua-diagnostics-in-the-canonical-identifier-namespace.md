---
{
  "id": "T-8afbc023",
  "kind": "task",
  "title": "Keep Lua diagnostics in the canonical identifier namespace",
  "status": "done",
  "parent": "E-435e4894",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Keep Lua diagnostics in the canonical identifier namespace

A policy author who finds a requirement by ID should get diagnostics at that same requirement when reporting it.

## Scope

In two resources, an `AlternativeId` using another object's real identifier can overwrite the report location even though `reqif.find` still returns the correct object. An alternative-only ID can also be accepted by `report` and `incoming` while `find` returns nil. Apply the same canonical check when indexing locations in `reqif-lua/src/lib.rs`.

## Acceptance criteria

- [x] A report's subject and related locations use the real object's provenance even if another node has the same alternative ID.
- [x] Alternative-only IDs are unknown wherever a model identifier is required.

## Verification

The implementer reproduced the location collision and alternative-only lookup
with two failing tests before moving location indexing below the canonical
identifier check. All eight `reqif-lua` policy tests passed with the change.
Alternative IDs still appear as snapshot navigation metadata. The Lua API
reference now explains the namespace used for `subject` and `related`.


## Acceptance record

2026-12-08T20:50:46+00:00 — agent: Independent reviewer confirmed canonical subject and related locations, consistent alternative-only behavior in all identifier queries, preservation of navigation metadata, and the guide update. All eight policy tests and formatting/whitespace checks passed.
