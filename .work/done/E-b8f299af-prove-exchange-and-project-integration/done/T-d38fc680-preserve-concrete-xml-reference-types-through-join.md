---
{
  "id": "T-d38fc680",
  "kind": "task",
  "title": "Preserve concrete XML reference types through join",
  "status": "done",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Preserve concrete XML reference types through join

ReqIF importers need a diagnostic when a typed XML reference names a different
concrete family from its target. Today an `ATTRIBUTE-DEFINITION-REAL-REF` in
`EDITABLE-ATTS` can resolve to a string definition and silently change on export.
Found during T-ba922a9f.

## Scope

Keep the XML reference's exact target kind until `Store::join`, after definition
inference. The OMG XSD lists concrete tags but uses `IDREF` for their values;
target-kind matching is a semantic check. Preserve the existing untyped event
and custom event sink API.

## Acceptance criteria

- [x] A mismatched XML reference is rejected at join with the reference location
  and both concrete kinds; matching references still resolve, including when a
  target definition is inferred from another resource.
- [x] Existing untyped callers and `emit`-only sinks continue to work, and
  `OffsetSink` forwards typed references with the translated span.

The cross-resource regression failed on the `v0.1.1` implementation because
the mismatched reference joined successfully. It now checks both resource
orders, matching and mismatched tags, exact XML reference bytes, and the related
TOML definition location. The core tests cover the `emit`-only fallback through
a trait object, offset forwarding and builder poisoning. The XML same-file test
preserves the valid real sibling to isolate the mismatched string target.

Locked workspace tests passed on stable and Rust 1.91, together with formatting,
strict Clippy, Rustdoc and mdBook. The CLI rejected the schema-valid mismatch at
bytes `3018..3020` (`AD`), with the target declaration as a related location.
It still checked the original fixture and produced schema-valid exports for
the supported RMF fixtures listed in T-ba922a9f.

The independent reviewer verified type checking after inference, compatibility
with existing event sinks, offset forwarding and poisoning. Their focused run
across core, XML, TOML and the CLI passed 170 tests and one doctest. Temporary
storage for typed references was inspected but not benchmarked.


## Acceptance record

2026-12-10T15:51:50+00:00 — agent: Independent reviewer verified post-inference exact kind checking, original byte spans and related target, compatibility, offset translation and poisoning. 170 focused tests and one doctest passed; stable and Rust 1.91 workspace checks passed.
