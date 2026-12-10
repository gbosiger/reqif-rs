---
{
  "id": "T-cd6049b8",
  "kind": "task",
  "title": "Index source lines once for provenance lookups",
  "status": "done",
  "parent": "E-a7e9b086",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Index source lines once for provenance lookups

Avoid rescanning a file from byte zero for every automatic locator in a large
resource.

## Scope

`source_locator` currently counts all preceding line breaks for each
declaration. With 12,000 compact objects and one worker, the debug CLI took
14.85 s with the objects in one file and 1.63 s with the same declarations
split across 12 files. Index line starts lazily per `LoadedSource` and retain
the current UTF-8 byte span, LF line break, and Unicode column rules.

## Acceptance criteria

- [x] Locator strings and invalid-span diagnostics retain the existing contract.
- [x] The concentrated workload improves without a new persisted cache or a change to the public API.

## Verification

The same corpus and debug CLI command with the line index took 0.447 s for
one object file and 0.449 s for 12 files (single runs, Linux x86-64, one
worker). Both cases still joined 12,000 objects into 24,005 nodes. Generate
each object as `{id="REQ-NNNNN",type="TYPE"},` on its own line inside a
compact `spec-object` array, declare `TYPE` in a separate file, and run
`cargo-req check --jobs 1` with all files as `--input`.

The index is lazy and in memory; it shares initialized offsets when a loaded
source is cloned. Columns still count characters within their line, so a
very long single line is outside the measured improvement. Existing Unicode,
CRLF, EOF and invalid-range checks, workspace tests, Clippy, formatting and
Rustdoc passed.


## Acceptance record

2026-12-09T10:54:59+00:00 — agent: Independent reviewer compared the old and new locator calculations at 54,121 valid UTF-8 byte offsets and confirmed the unchanged diagnostics and Clone/Send/Sync. The workspace passed and a 12,000-object single-file debug check fell from 14.849 s to 0.447 s on the same corpus.
