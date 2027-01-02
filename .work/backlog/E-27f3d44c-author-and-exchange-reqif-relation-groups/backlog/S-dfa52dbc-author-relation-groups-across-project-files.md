---
{
  "id": "S-dfa52dbc",
  "kind": "story",
  "title": "Author relation groups across project files",
  "status": "backlog",
  "parent": "E-27f3d44c",
  "depends_on": [
    "T-3212cfb1"
  ],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Author relation groups across project files

A team keeping requirements in source control wants to declare a group in one file and reuse specifications and links authored elsewhere.

## Behavior

Add a compact `reqif.relation-group` declaration using the shared compact resolver for TOML and YAML. Proposed fields are `id`, `long_name`, `type`, `source_specification`, `target_specification`, and optional `spec_relations`, with the existing metadata, defaults, and locator conventions. Verify the legacy TOML spelling `reqif.content.relation_groups` against the draft in `AGENTS.md`; keep its explicit timestamp requirements. Reuse model bindings rather than adding adapter-specific DTOs or a parallel schema.

## Acceptance criteria

- [ ] An example passes `cargo req check` with the group, its type, specifications, and member relations split across files; equivalent compact TOML and YAML resolve to the same group shape.
- [ ] Legacy TOML loads the same group shape, and invalid authored references identify the original field or list entry.

Verification: update the authoring reference and use the split-source example for the epic's XML round trip once S-469edf7d is available.
