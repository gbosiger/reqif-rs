---
{
  "id": "T-27c92266",
  "kind": "task",
  "title": "Parse Rustdoc ReqIF fences by line boundaries",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Parse Rustdoc ReqIF fences by line boundaries

A Rust author should be able to describe Markdown syntax in a requirement without prematurely closing its Rustdoc fence.

## Scope

Confirmed through the CLI: a valid `reqif-spec` fence with `values = {text = "The renderer shall print ``` verbatim."}` fails with an incomplete TOML string. `doc_fence` in `crates/reqif-rust/src/compact.rs` searches for a closing marker substring without checking line boundaries. Match proper fence lines and preserve existing byte mappings, ignored fences and unterminated-block diagnostics.

## Acceptance criteria

- [x] An otherwise valid Rustdoc declaration preserves inline backticks as text and recognizes its explicit closer.
- [x] Other Markdown examples and source offsets keep their documented behavior.

The regression reproduced an invalid basic string on the previous parser.
The updated test checks Unicode plus CRLF spans, inline backticks, ordinary
prose, longer non-ReqIF fences, and unterminated closers. The focused Rust
suite, locked workspace tests on stable and 1.91, and mdBook passed.

Review reproduced an incorrect opener span when an earlier identical marker
appeared in prose within one block comment. Opener locations now prefer the
offset of the matched line, with a regression covering that block comment.


## Acceptance record

2026-12-09T16:19:26+00:00 — agent: Independent review reproduced a false opener span in one block comment, then independently reran the regression in an isolated build and confirmed the offset fix. All 11 Rust adapter tests passed.
