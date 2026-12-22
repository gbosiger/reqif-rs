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

The YAML subset rejects null values, anchors, aliases, tags, directives,
multiple documents, duplicate mapping keys, non-string mapping keys, and
unsupported numeric forms. Use lowercase `true` and `false`, decimal
integers without a leading `+` or redundant zeroes, and decimal or exponent
real numbers. Integers must fit in `i64`; reals are converted to finite `f64`
values and may round. Quote text that resembles a number, including a date
without a time, to avoid the numeric-form checks.

A standalone YAML file may begin with one UTF-8 byte order mark (BOM).
Diagnostics use the original file offsets. Raw control characters forbidden
by YAML are rejected. YAML input does not support the verbose structural
TOML representation.
