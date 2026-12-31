# Compact TOML

Compact TOML removes ReqIF's structural boilerplate while preserving explicit IDs
and relationships:

```toml
[reqif]
datatype = [{id = "DT-TEXT", kind = "string", max_length = 4096}]
attribute-definition = [{id = "AD-TEXT", key = "text", datatype = "DT-TEXT"}]
spec-object-type = [{id = "SOT-REQ", attributes = ["AD-TEXT"]}]
spec-relation-type = [{id = "SRT-REFINES"}]
spec-object = [
  {id = "REQ-A", type = "SOT-REQ", values = {text = "User requirement"}},
  {id = "REQ-B", type = "SOT-REQ", values = {text = "Software requirement"}},
]
spec-relation = [{id = "REL-B-A", type = "SRT-REFINES", source = "REQ-B", target = "REQ-A"}]
specification = [{id = "SPEC", children = ["REQ-A", "REQ-B"]}]
```

Arrays of tables such as `[[reqif.datatype]]` are equivalent. Every attribute
definition has exactly one owning type through `attributes`; its `key` selects the
corresponding entry in an object's `values` table.

Unknown fields, keys, duplicate IDs, missing references, ambiguous ownership, and
wrong native value families are errors.

`specification.children` also accepts recursive hierarchy tables, and
`[[reqif.spec-hierarchy]]` provides a flat low-level declaration with an explicit
`parent`. See [Specifications and Hierarchy](hierarchy.md).

## Enumerations

Enumeration datatypes own identifiable literals. Each literal requires a unique
integer `key` and an explicit `other_content` string:

```toml
[[reqif.datatype]]
id = "DT-STATUS"
kind = "enumeration"
specified_values = [
  {id = "ENUM-DRAFT", key = 1, other_content = "", long_name = "Draft"},
  {id = "ENUM-DONE", key = 2, other_content = "", long_name = "Done"},
]

[[reqif.attribute-definition]]
id = "AD-STATUS"
key = "status"
datatype = "DT-STATUS"
multi_valued = false

[[reqif.spec-object-type]]
id = "SOT-REQ"
attributes = ["AD-STATUS"]

[[reqif.spec-object]]
id = "REQ-001"
type = "SOT-REQ"
values = {status = ["ENUM-DRAFT"]}
```

Selections are arrays of literal IDs, including for a single-valued definition.
Every selected literal must belong to the definition's datatype. Duplicate
selections, duplicate literal keys, and multiple selections when `multi_valued` is
`false` are validation errors. Literals receive source locators like other compact
identifiable declarations.

## Defaults

```toml
[reqif.defaults]
last_change = "2026-09-08T00:00:00Z"
creation_time = "2026-09-08T00:00:00Z"
identifier = "DOC-PROJECT"
title = "Project requirements"
max_length = 4096
```

These are the only supported default keys. Without overrides, compact declarations
use `1970-01-01T00:00:00Z`; generated headers use ID `DOC-REQIF`, title
`Requirements`, ReqIF version `1.2`, and `cargo-req` as both tool IDs.
An explicit header supplies its own tool IDs.

Omitted integer bounds are `i64::MIN` and `i64::MAX`. Real bounds use finite `f64`
extremes and default to accuracy 16. Numeric constraints belong on datatypes.

## Structural TOML

The TOML adapter also accepts a verbose structural representation of ReqIF
containment. Nested tables express ownership; sibling declaration order never does.
Structural input requires all model-required fields, including `last_change` and
header `creation_time`, as quoted RFC3339 strings. Compact defaults do not fill
structural omissions. Structural attribute definitions can use typed
`default_value` tables for supported value families; compact definitions do
not accept `default_value`.

The structural TOML walker does not supply XHTML payloads. To author XHTML
values, use compact declarations with the XHTML datatype.

The large first TOML block in `AGENTS.md` is retained as a structural-authoring
fixture. It includes unsupported families, uses a deliberately incomplete literal
shape, and omits required timestamps, so it is not an executable production
document.
