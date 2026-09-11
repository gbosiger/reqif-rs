# Specifications and Hierarchy

A `SpecObject` stores canonical content. A `Specification` presents objects in an
ordered tree of `SpecHierarchy` nodes. Each hierarchy node references an object;
it does not own or copy that object.

## Direct Authoring

Compact specification children accept an object ID string or a recursive hierarchy
table:

```toml
[[reqif.specification]]
id = "SPEC-SYSTEM"
children = [
  {id = "H-SECTION", object = "SECTION", children = [
    "REQ-A",
    {object = "REQ-B", is_editable = false},
  ]},
]
```

Hierarchy tables accept the standard ReqIF properties `id`, `object`, `children`,
`is_editable`, `is_table_internal`, `editable_attributes`, `last_change`, and
`alternative_id`. An omitted `id` is generated deterministically from the
specification, complete child-index path, and object ID. The original flat string
shorthand keeps its established generated IDs.

A flat low-level declaration uses `parent` to identify its containing compact
`Specification` or another flat `SpecHierarchy` declaration:

```toml
[[reqif.spec-hierarchy]]
id = "H-REQ-A"
parent = "SPEC-SYSTEM"
object = "REQ-A"
```

Rust supports equivalent `reqif-specification` and `reqif-hierarchy` fences. A
project may also provide pass-through `#[reqif_specification(...)]` and
`#[reqif_hierarchy(...)]` procedural attributes. These attributes are parsed
directly; the application or project macro crate must define them so rustc accepts
the source.

`is_table_internal` has its narrow ReqIF meaning: it marks requirement-bearing
nodes inside a table representation. It is not a generic marker for generated or
organizational nodes.

## Generated Source View

`cargo-req` can generate a separate source-structure `Specification`; see
[Workspace Discovery](../workspace-discovery.md). This is an optional presentation
of the same objects, not an alternate object model. Directly authored
specifications continue to coexist with it.
