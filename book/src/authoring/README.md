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

All resources are fragments of one ReqIF document. References, ownership, keys,
profiles, defaults, and identifiers are resolved across the complete batch; source
order does not infer ownership.

There are no generated requirement constants, generated application structs, or
required runtime dependencies in application crates.

Start with [Compact TOML](compact-toml.md) or [Compact YAML](compact-yaml.md).
Use [Markdown](markdown.md) or [Rust Declarations](rust.md) when requirements
belong beside other authored content.
