---
{
  "id": "T-626e63ff",
  "kind": "task",
  "title": "Review the reqif-toml adapter",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Review the reqif-toml adapter

Review compact and structural TOML behavior before changing either input path.

## Scope

Trace `load`, `emit` and `emit_at` through `lib.rs` and `bindings.rs`. Compare compact/legacy routing, unknown field rejection, span offsets and model-driven bindings. Preserve the first TOML block in `AGENTS.md` and distinguish syntax emission from successful validation.

## Acceptance criteria

- [x] The review identifies supported entry points, verified behavior, and any reproducible binding or position defects as follow-up tickets.

## Verification

`load` and `TomlLoader` keep compact declarations as generic spanned syntax
and send structural fields through model events. Unknown structural keys
and malformed compact envelopes fail at load; unknown compact declaration
fields, defaults, and value keys fail at join. An untagged structural
definition inferred its string datatype across resources; its
enumeration-only `multi_valued` field was rejected after inference.

`emit` and `emit_at` reject compact declarations before emitting events. A
recording sink accepted an incomplete header that `load` rejected.
`emit_at` shifted event/frontend spans exactly once, including Unicode and
individual array references; sink primary and related locations passed
through unchanged. Overflow was rejected before emission. Only `load` adds
locators, and explicit alternative IDs win.

The structural adapter does not emit XHTML payloads. A string at the
legacy XHTML slot failed shape validation and an empty table failed the
builder's payload check, while compact XHTML joined successfully. The guide
records that boundary, quoted structural timestamps, and structural typed
defaults. The first `AGENTS.md` example remains a containment fixture.

T-958bb980 tracks exact spans for wrong-shaped compact array elements and
unknown nested `alternative_id` fields. The audit passed the 41 TOML tests,
the doctest and all three targeted core inference tests.

Independent review also verified one-time span shifting, structural typed
defaults, the XHTML boundary, and that the first TOML fence in `AGENTS.md`
is byte-for-byte unchanged.


## Acceptance record

2026-12-22T16:32:11+00:00 — agent: Independent review confirmed load versus emit validation, single span shifts, structural defaults, the XHTML payload boundary and the unchanged AGENTS.md fixture.
