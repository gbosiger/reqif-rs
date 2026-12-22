---
{
  "id": "T-502fac1c",
  "kind": "task",
  "title": "Handle UTF-8 BOMs at authoring file boundaries",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Handle UTF-8 BOMs at authoring file boundaries

Authors whose editors write a UTF-8 byte order mark (BOM) need a document
whose first declaration and source locations behave predictably.

## Scope

T-7134c7aa reproduced a BOM altering a YAML key and hiding the first
Markdown opener. Treat one leading BOM as file metadata in standalone YAML
and Markdown. Preserve the original source buffer and byte offsets.
Reject a BOM at the start of an embedded YAML body; it is not the start
of a file. U+FEFF inside a quoted scalar remains content.

## Acceptance criteria

- [x] A BOM-prefixed YAML mapping or first Markdown fence loads with original
  spans; a prohibited directive after a standalone BOM reports the `%` byte.
- [x] A leading BOM in a Markdown fence body is rejected at the BOM bytes;
  quoted U+FEFF is preserved.

File entry points parse after the three-byte prefix and keep the original
buffer for diagnostics and locators. A second YAML BOM and a BOM at the
start of a Markdown YAML body produce diagnostics over the BOM itself.
Standalone/embedded tests cover the original spans, quoted U+FEFF, and a
prohibited directive after a BOM. Workspace suites passed on stable
Rust and Rust 1.91.

Independent review found that a second leading Markdown BOM silently
omitted valid fences. The loader now rejects it at `3..6`, matching the
standalone YAML rule; the regression checks the original three bytes.
Independent follow-up exported all three probe declarations with zero
or one BOM and produced no XML for two. Embedded and quoted cases
also passed.


## Acceptance record

2026-12-22T16:41:32+00:00 — agent: Independent follow-up confirmed zero/one BOM preserve all Markdown fences, two fail at bytes 3..6, standalone YAML offsets are original, and embedded versus quoted BOM is distinguished.
