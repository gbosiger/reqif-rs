---
{
  "id": "T-1f3c198f",
  "kind": "task",
  "title": "Buffer XML file export before atomic publication",
  "status": "done",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Buffer XML file export before atomic publication

Large CLI exports should avoid repeated small writes to the temporary file.

## Scope

T-9311c65a measured 4,316 ms writing 64.3 MB directly versus 247 ms with a
64 KiB buffer, with matching output hashes. Buffer CLI file output and
explicitly flush successfully before persistence. Keep library `Write`
semantics, stdout, preflight, and path alias checks unchanged.

## Acceptance criteria

- [x] File output matches stdout for the same document, and validation, serialization or flush failure cannot replace an existing destination.
- [x] The library writer contract and stdout path are unchanged.

The CLI file and stdout outputs matched byte-for-byte on the 66,167,439-byte
mixed-format benchmark document. All 20 CLI tests passed, including stdout
parity, output alias guards and preservation of an existing destination on
validation or serialization failure. The reviewer verified that the explicit
flush must succeed before persistence; a real flush failure was not injected.


## Acceptance record

2026-12-09T11:00:21+00:00 — agent: Independent reviewer confirmed serialization and explicit flush precede persistence, with library and stdout unchanged. CLI tests passed; cmp verified 66,167,439 bytes of file and stdout output match.
