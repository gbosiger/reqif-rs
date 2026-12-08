---
{
  "id": "T-4d6d33a4",
  "kind": "task",
  "title": "Reject Markdown fences without a valid explicit closer",
  "status": "backlog",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Reject Markdown fences without a valid explicit closer

A design-document reader should not get a requirement from a block that lacks the explicit closing fence promised by the authoring guide.

## Scope

Confirmed with `cargo req check --input types.toml --input unclosed.md`: a valid `reqif-spec` body followed by three backticks and U+00A0 at end of file loads as a requirement. CommonMark does not recognize that as a closer, but `fence_body` in `crates/reqif-md/src/lib.rs` uses Unicode `trim()` and accepts it. Align the closing-line test with the Markdown parser and preserve source offsets.

## Acceptance criteria

- [ ] An otherwise valid requirement with only the U+00A0 false closer is rejected as unterminated at the original Markdown block.
- [ ] Valid explicit closers and their source spans still work.
