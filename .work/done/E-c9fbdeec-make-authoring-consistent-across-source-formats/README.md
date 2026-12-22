---
{
  "id": "E-c9fbdeec",
  "kind": "epic",
  "title": "Make authoring consistent across source formats",
  "status": "done",
  "parent": null,
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "feature/E-c9fbdeec-make-authoring-consistent-across-source-formats",
  "base_branch": "master"
}
---
# Make authoring consistent across source formats

A team moving declarations between configuration, design documents, and source code needs predictable interpretation and useful errors.

## Scope and delivery

Review each adapter on its own terms, then demonstrate shared behavior on a mixed document. Preserve intentional format differences and leave model validation in core. Use the existing structural TOML fixture as compatibility evidence, not as the product's only authoring design.

The exchange prerequisite shipped on `master` before `v0.1.2`. The authoring
branch descends from that tag and integrates into `master`.

## Acceptance criteria

- [x] Shared definitions resolve the same native values and links across supported formats, with source-appropriate locations.
- [x] Intentional restrictions and format-specific behavior agree with the authoring guide and have representative checks.

## Verification

The CLI test `compact_formats_share_model_types_values_and_diagnostics` loads
one schema and four object formats, plus a Rust-authored typed relation from
the YAML object to the Markdown object. Serial and parallel export produce
identical bytes. XML reimport resolves every object type, attribute definition,
value and relation endpoint, and preserves each format's locator. An unknown
value key reports the original value's byte range in each format, including
non-ASCII text.

Independent review also loaded all seven datatype families across the four
formats, checked typed relations and hierarchy, and compared serial, parallel,
and XML re-export bytes. An ordinary compatible document exported identically
on `v0.1.2`. Imported types accepted compact references by ID and rejected
compact value keys at the original type reference. The structural TOML fixture
is byte-for-byte unchanged and its containment checks passed.

Independent adapter reviews covered the documented lexical, syntax and
validation boundaries, including bare and mixed CR Markdown, repeated
BOM rejection, strict YAML directives and raw characters, and exact
empty-block and profile diagnostics. The final suite passed 265 tests on
stable Rust and Rust 1.91. Strict Clippy, formatting, Rustdoc, mdBook, the
ticket board and all four demo roots passed.


## Acceptance record

2026-12-22T16:41:33+00:00 — agent: Independent epic review verified seven native value families across compact TOML/YAML, Markdown and Rust, typed relation and hierarchy resolution, byte-identical serial/parallel and XML round trips, original diagnostics/locators and unchanged legacy fixture. All child reviews passed; 265 workspace tests passed on stable and Rust 1.91.
