# Authoring

The primary workflow combines compact configuration with declarations near the
relevant design or application content:

- Use compact TOML or YAML for datatypes, attribute definitions,
  object/relation types, defaults, specification structure, and reusable
  configuration.
- Use top-level ReqIF fences in Markdown for YAML-backed declarations in design
  documents. Ordinary Markdown remains prose and is not rendered into ReqIF.
- Use exact Rustdoc fences for requirements and relations owned by Rust items.
- Use project-owned attributes for implementation or test evidence when needed.

All resources are fragments of one ReqIF document. The join resolves references
across the batch and applies compact ownership, keys, profiles and defaults.
Source order does not infer ownership.

## Mixing authoring formats

| Declaration | What it can use |
|---|---|
| Compact declaration with a `values` table | A compact type with attribute definitions that declare the keys used in the table |
| Compact declaration without `values` | A type from any supported format, provided its kind matches the declaration |
| Structural TOML or XML declaration with explicit attribute values | Definitions in the owning type, referenced by model ID, including definitions authored in compact files |

Compact keys are authoring metadata. Legacy TOML definitions and imported
XML types do not provide them, and exporting a compact type as XML does not
keep its keys. Use the original compact definitions when authoring values
by key, or use explicit definition IDs in structural TOML or XML. A compact
`values` table on an imported type is rejected with a diagnostic at the
type reference.

There are no generated requirement constants, generated application structs, or
required runtime dependencies in application crates.

Start with [Compact TOML](compact-toml.md) or [Compact YAML](compact-yaml.md).
Use [Markdown](markdown.md) or [Rust Declarations](rust.md) when requirements
belong beside other authored content.
