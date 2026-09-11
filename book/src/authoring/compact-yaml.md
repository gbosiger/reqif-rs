# Compact YAML

Compact YAML represents the same declarations and joins through the same resolver
as compact TOML. A complete YAML resource has exactly one top-level `reqif`
mapping:

```yaml
reqif:
  datatype:
    - id: DT-TEXT
      kind: string
      max_length: 4096
  attribute-definition:
    - id: AD-TEXT
      key: text
      datatype: DT-TEXT
  spec-object-type:
    - id: SOT-REQ
      attributes: [AD-TEXT]
  spec-object:
    - id: REQ-001
      type: SOT-REQ
      values:
        text: Users shall be able to log in.
  specification:
    - id: SPEC
      children: [REQ-001]
```

Declaration families such as `datatype`, `spec-object`, and `specification` are
sequences of mappings. `defaults`, `annotations`, and `declarations` are singleton
mappings. The fields, ownership rules, profiles, native value families, and
deterministic defaults are otherwise the compact rules described in
[Compact TOML](compact-toml.md).

The accepted YAML subset is intentionally strict and lossless. Null values,
anchors, aliases, tags, directives, multiple documents, duplicate mapping keys,
non-string mapping keys, and custom numeric forms are rejected. Use canonical
decimal integers and finite decimal or exponent real numbers; quote values that
should remain strings. YAML input does not support the verbose structural TOML
representation.
