---
{
  "id": "T-27c92266",
  "kind": "task",
  "title": "Parse Rustdoc ReqIF fences by line boundaries",
  "status": "backlog",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Parse Rustdoc ReqIF fences by line boundaries

A Rust author should be able to describe Markdown syntax in a requirement without prematurely closing its Rustdoc fence.

## Scope

Confirmed through the CLI: a valid `reqif-spec` fence with `values = {text = "The renderer shall print ``` verbatim."}` fails with an incomplete TOML string. `doc_fence` in `crates/reqif-rust/src/compact.rs` searches for a closing marker substring without checking line boundaries. Match proper fence lines and preserve existing byte mappings, ignored fences and unterminated-block diagnostics.

## Acceptance criteria

- [ ] An otherwise valid Rustdoc declaration preserves inline backticks as text and recognizes its explicit closer.
- [ ] Other Markdown examples and source offsets keep their documented behavior.
