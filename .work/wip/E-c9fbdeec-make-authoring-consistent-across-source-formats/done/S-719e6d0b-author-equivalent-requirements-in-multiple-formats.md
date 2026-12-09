---
{
  "id": "S-719e6d0b",
  "kind": "story",
  "title": "Author equivalent requirements in multiple formats",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Author equivalent requirements in multiple formats

A project keeps shared types in configuration while different teams author requirements in design docs and application code.

## Behavior

Keep one shared type and key, and supply equivalent authored values from compact TOML, YAML, Markdown and Rust. Compare IDs, resolved kinds, values and references separately from format-specific provenance. Repeat with an undeclared key in a supported site.

## Acceptance criteria

- [x] Equivalent declarations resolve to equivalent model values and references.
- [x] An invalid key is rejected at the original authored location in each format.

`compact_formats_share_model_types_values_and_diagnostics` in the CLI suite
loads TOML, YAML, Markdown and Rust objects against one shared schema. After
XML exchange, each resolves the same type and definition IDs and has the
same typed string value. Changing the value key in each original file
produces the same semantic diagnostic with the exact source byte range.


## Acceptance record

2026-12-09T16:19:26+00:00 — agent: The independent reviewer ran the four-format CLI test in a clean build and verified common string values and model references and precise per-format unknown-key diagnostics.
