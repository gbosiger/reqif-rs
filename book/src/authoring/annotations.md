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
