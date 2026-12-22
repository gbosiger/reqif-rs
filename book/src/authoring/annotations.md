# Project Annotations

Projects can own syntax-only attributes and bind exact paths through TOML:

```toml
[reqif.annotations.implementation]
macros = ["implements", "project_macros::implements"]
type = "SOT-COVERAGE"
relation_type = "SRT-IMPLEMENTS"
id_prefix = "IMPL"
values = {kind = "implementation"}
```

```rust
#[implements("REQ-001")]
fn login() {}
```

The collector does not expand the attribute. It records one or more unsuffixed
string target IDs and selects only paths registered by the joined configuration.
Unregistered attributes and their argument errors are ignored.

Annotation and declaration profiles match the full syntactic path. Register
`implements` for a bare use and `project_macros::implements` for a qualified use.
Write registrations and named Markdown fence paths without a leading `::`; Rust
uses may have one. Imports, aliases, and reexports do not affect matching.

Each `::`-separated segment follows Rust's Unicode identifier character rules
(`XID_Start` or `_`, followed by `XID_Continue`; `_` alone is not a name).
Write raw identifiers with or without `r#` in configuration: `type` and `r#type`
both select `#[r#type(...)]` and count as duplicate registrations. Raw spellings
of `crate`, `self`, `super`, `Self`, and `_` are invalid. Matching is case-sensitive
and does not perform Unicode NFC normalization: composed and decomposed spellings
are distinct.

The bare names `doc`, `reqif_specification`, and `reqif_hierarchy` are reserved,
including their raw spellings. Qualified names such as `project::doc` can be
registered normally.

- `type` selects the generated evidence object's `SpecObjectType`.
- `relation_type` creates a relation from that object to each declared target.
- `values` and `relation_values` assign native values through owned keys;
  enumeration values use arrays of literal IDs.
- `id_prefix` derives a readable object ID from the final Rust item name.
- Without `id_prefix`, objects use stable `C_<uuid>` identifiers.
- Generated relations use stable `R_<uuid>` identifiers.

Profiles are validated even when unused. Generated annotation objects cannot become
annotation targets. Static evidence does not prove execution or satisfaction;
project policy remains a separate check.

## Named Declarations

Declaration profiles map named Rust attribute fields directly to an ordinary
`SpecObjectType`:

```toml
[reqif.declarations.tool_req]
macros = ["tool_req", "project_macros::tool_req"]
type = "SOT-TOOL-REQ"

[reqif.declarations.tool_req.links]
verifies = "SRT-VERIFIES"
```

```rust
#[tool_req(
    id = "tool_req__loader",
    content = "The loader shall accept TOML.",
    version = 1,
    verifies = ["tool_req__parser"],
)]
fn loader() {}
```

`id` is required. `long_name`, `description`, and `last_change` map to model
properties. Other fields resolve through keys owned by the selected type. Link
fields accept one target string or an array and create typed `SpecRelation`s.
Unknown fields and invalid native values fail at join. As with evidence annotations,
only exact registered macro paths are selected.
