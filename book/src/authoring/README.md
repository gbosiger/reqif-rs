# Authoring

The primary workflow combines shared definitions in compact TOML with declarations
near application code:

- Use TOML for datatypes, attribute definitions, object/relation types, defaults,
  specification structure, and reusable configuration.
- Use exact Rustdoc fences for requirements and relations owned by Rust items.
- Use project-owned attributes for implementation or test evidence when needed.

All resources are fragments of one ReqIF document. References, ownership, keys,
profiles, defaults, and identifiers are resolved across the complete batch; source
order does not infer ownership.

There are no generated requirement constants, generated application structs, or
required runtime dependencies in application crates.
