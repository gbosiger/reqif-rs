---
{
  "id": "E-c9fbdeec",
  "kind": "epic",
  "title": "Make authoring consistent across source formats",
  "status": "wip",
  "parent": null,
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "feature/E-c9fbdeec-make-authoring-consistent-across-source-formats",
  "base_branch": "feature/E-b8f299af-prove-exchange-and-project-integration"
}
---
# Make authoring consistent across source formats

A team moving declarations between configuration, design documents, and source code needs predictable interpretation and useful errors.

## Scope and delivery

Review each adapter on its own terms, then demonstrate shared behavior on a mixed document. Preserve intentional format differences and leave model validation in core. Use the existing structural TOML fixture as compatibility evidence, not as the product's only authoring design.

## Acceptance criteria

- [ ] Shared definitions resolve the same native values and links across supported formats, with source-appropriate locations.
- [ ] Intentional restrictions and format-specific behavior agree with the authoring guide and have representative checks.
