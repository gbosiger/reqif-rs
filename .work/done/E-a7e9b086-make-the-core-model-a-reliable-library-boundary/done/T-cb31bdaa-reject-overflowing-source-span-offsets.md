---
{
  "id": "T-cb31bdaa",
  "kind": "task",
  "title": "Reject overflowing source span offsets",
  "status": "done",
  "parent": "E-a7e9b086",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Reject overflowing source span offsets

A library caller embedding a source fragment should get a diagnostic when its
offset cannot be represented, without sending wrapped locations to the sink.

## Scope

`reqif_core::events::OffsetSink::emit` and `reqif_toml::emit_at` add offsets
without overflow checks. Cover the public sink directly and the TOML adapter
with a valid and invalid extracted fragment. Preserve the existing one-time
offset and sink-diagnostic forwarding semantics.

## Acceptance criteria

- [x] An unrepresentable source span yields a diagnostic before any invalid event reaches the sink.
- [x] Existing representable inputs still shift events and frontend diagnostics once.

## Verification

The new public API test panicked on the original code. It now checks overflow
through both `emit_at` and `OffsetSink`, confirms the TOML source is named, and
verifies nothing reached the sink. Existing offset and sink-diagnostic tests
passed with the workspace test suite. Formatting, Clippy, Rustdoc, and mdBook
all passed.


## Acceptance record

2026-12-08T20:56:18+00:00 — agent: Independent reviewer confirmed checked endpoints before emit, unchanged signatures, one-time shifting and unchanged sink diagnostics. All 17 TOML loader tests passed.
