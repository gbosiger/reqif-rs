---
{
  "id": "S-719e6d0b",
  "kind": "story",
  "title": "Author equivalent requirements in multiple formats",
  "status": "backlog",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Author equivalent requirements in multiple formats

A project keeps shared types in configuration while different teams author requirements in design docs and application code.

## Behavior

Keep one shared type and key, and supply equivalent authored values from compact TOML, YAML, Markdown and Rust. Compare IDs, resolved kinds, values and references separately from format-specific provenance. Repeat with an undeclared key in a supported site.

## Acceptance criteria

- [ ] Equivalent declarations resolve to equivalent model values and references.
- [ ] An invalid key is rejected at the original authored location in each format.
