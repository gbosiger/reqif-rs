---
{
  "id": "T-4d6d33a4",
  "kind": "task",
  "title": "Reject Markdown fences without a valid explicit closer",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Reject Markdown fences without a valid explicit closer

A design-document reader should not get a requirement from a block that lacks the explicit closing fence promised by the authoring guide.

## Scope

Confirmed with `cargo req check --input types.toml --input unclosed.md`: a valid `reqif-spec` body followed by three backticks and U+00A0 at end of file loads as a requirement. CommonMark does not recognize that as a closer, but `fence_body` in `crates/reqif-md/src/lib.rs` uses Unicode `trim()` and accepts it. Align the closing-line test with the Markdown parser and preserve source offsets.

## Acceptance criteria

- [x] An otherwise valid requirement with only the U+00A0 false closer is rejected as unterminated at the original Markdown block.
- [x] Valid explicit closers and their source spans still work.

The original parser passed the NBSP-terminated block. The fix matches the
pinned Markdown parser's closer spacing. The regression checks NBSP and tab
rejection and the original diagnostic range. A positive test checks longer
and indented closers and declaration spans across two sections.


## Acceptance record

2026-12-09T16:18:27+00:00 — agent: Independent reviewer ran CLI checks for the exact NBSP diagnostic range and a valid CRLF block with an indented longer closer. The original implementation failed the new regression.
