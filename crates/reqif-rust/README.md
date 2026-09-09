# Rust Authoring

Declare requirements on ordinary Rust items with one exact Rustdoc fence. The
body uses TOML fields and inline tables:

```rust
/// Authenticates a user before granting access.
///
/// ```reqif-spec
/// id = "REQ-001"
/// type = "SOT-REQ"
/// values = { text = "Users shall be able to log in." }
/// ```
fn login() {}
```

An exact `reqif-relation` fence declares `id`, `type`, `source`, and `target` in
the same form. Load the Rust source with compact TOML containing the referenced
datatypes, definitions, and types. Static collection checks Rust and fence syntax;
`Store::join` validates the complete ReqIF model across all resources.

## Project Annotations

Projects may define their own attribute macros and bind their exact paths to an
annotation profile:

```toml
[reqif]
datatype = [{id = "DT-TEXT", kind = "string"}]
attribute-definition = [{id = "AD-KIND", key = "kind", datatype = "DT-TEXT"}]
spec-object-type = [{id = "SOT-CODE", attributes = ["AD-KIND"]}]
spec-relation-type = [{id = "SRT-IMPLEMENTS"}]

[reqif.annotations.implementation]
macros = ["implements", "project_macros::implements"]
type = "SOT-CODE"
relation_type = "SRT-IMPLEMENTS"
id_prefix = "IMPL"
values = {kind = "implementation"}
```

```rust
#[implements("REQ-001")]
fn login() {}
```

The collector does not expand the macro. It records one or more unsuffixed string
target IDs and lets the complete resource batch select registered paths.

- `type` selects the generated `SpecObjectType`.
- `relation_type` selects the generated `SpecRelationType`; its relation links the
  generated evidence object to the declared target object.
- `id_prefix` derives the object ID from the final Rust item name. Without it,
  generated object IDs use stable `C_<uuid>` values.
- `values` and `relation_values` supply native scalar values through keys owned by
  the selected types. `relation_values` requires `relation_type`.
- `macros` registers exact qualified paths or explicit bare names. List qualified
  paths without leading `::`; uses may include it.
- Optional `target` and `evidence` select distinct object string keys for an
  object-only profile when no `relation_type` is configured.

All profiles are validated even when unused. Unknown fields, keys, value families,
duplicate registrations, missing endpoints, and generated-ID collisions fail.
Generated annotation objects cannot become annotation targets.

The [coverage demo](../../examples/coverage-demo/README.md) owns working
`implements` and `tests` procedural macros. Its `tests` macro also adds Rust's
`#[test]`; static evidence itself proves neither execution nor satisfaction.

## Collection Boundary

- Exact `reqif-spec` and `reqif-relation` documentation fences are recognized.
- Ordinary item attributes and impl methods are candidate annotation sites. Fields,
  variants, parameters, expressions, trait methods, foreign items, and associated
  const/type attributes are not.
- Unregistered attributes and their argument errors are ignored at join. Registered
  project annotations require one or more comma-separated string IDs.
- Imports, aliases, reexports, shadowing, arbitrary macro expansion, external
  modules, and `include!` are not resolved.
- All parsed `cfg` branches participate. Opaque macro templates are not scanned.
- Evidence item names include inline modules, enclosing functions, and impl self
  types, such as `auth::Service::verify`.

`load` retains generic spanned authoring syntax in `ResourceStore`; it does not
create a header or resolve model references. Rust files with no collected ReqIF
data still must parse, but `cargo req` omits them from the joined resource count.

## Source Provenance

Documentation declarations and records generated from project annotations receive
an `AlternativeId` of the form
`reqif-source:<percent-encoded-path>#Lline:Ccolumn`. Lines and Unicode-character
columns are one-based at the original declaration. An explicit `alternative_id`
in a documentation fence wins the single model slot.

External alternative IDs are not indexed by `Store::find` and may repeat. XML
preserves them.

Caller-provided source names control locator paths. The CLI makes metadata paths
workspace-relative and explicit inputs current-directory-relative when possible.
Generated object, relation, and hierarchy IDs are stable UUIDv5-based identifiers;
source line changes move locators but do not change generated identity.
