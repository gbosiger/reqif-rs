# ReqIF Macros

Generic syntax-only attributes attach declarations to ordinary Rust items:

```rust
#[reqif_macros::spec_object(
    id = "REQ-001", type = "SOT",
    values(text = "hello", n = 1, enabled = true)
)]
fn login() {}

#[reqif_macros::spec_relation(
    id = "REL", type = "SRT", source = "A", target = "B",
    values = { text: "trace", scores: [1, 2] }
)]
fn relation_evidence() {}

#[reqif_macros::trace(profile = "demo-implements", target = "REQ-001")]
fn implementation() { login(); }
```

These attributes are an optional direct form: `reqif-rust` also collects exact
Rustdoc `reqif-spec` and `reqif-relation` fences on the same supported item sites.
Documentation fences use TOML fields such as `id = "REQ-001"` and cannot be
combined with either direct declaration attribute on one item.

`spec_object` and `spec_relation` return the original item with a concise Rustdoc
reference appended after existing documentation. Object references show only the
escaped identifier; relation references show the relation identifier and any
present source/target identifiers. They contain no doctest code and generate no
constants, `Requirement` values, runtime code, or tests. `spec` and `relation`
remain documented compatibility aliases. `reqif_spec` and `reqif_relation` are
older plain syntax-only aliases without generated Rustdoc. `#[reqif:spec]` is not
Rust attribute syntax and is unsupported; TOML role keys are unchanged.

Fence declarations can remain hidden in rendered Rustdoc while a concise ID stays
visible:

````rust
/// Addition requirements.
///
/// <!-- ReqIF declaration used by static collection.
/// ```reqif-spec
/// id = "REQ-ADD"
/// type = "SOT"
/// values = { statement = "Add two operands." }
/// ```
/// -->
///
/// Requirement: `REQ-ADD`
pub mod addition {}
````

Rustdoc suppresses the HTML comment, while `reqif-rust` still reads the exact source
fence. The visible ID line is ordinary documentation and stays under author control.

All declaration attributes require exactly one string-literal `id`.
Other fields are generic syntax, not a compile-time ReqIF schema. Native values
are unsuffixed strings, booleans, `i64` integers, finite `f64` numbers, maps, and
arrays. Calls, interpolation, and arbitrary expressions are rejected. Nested
parentheses use `key = value`; braced maps use `key: value`. Trailing commas are
allowed. Keywords such as `type` are accepted as keys.

`trace` requires exactly `profile` (an unsuffixed string literal) and `target`
(an unsuffixed string literal or plain symbolic path), in either order. Unknown
and duplicate fields are errors. The profile names project-configured generation
of an object and relation; the macro itself neither generates records nor checks
configuration, target existence, symbol resolution, or requirement satisfaction.
These attributes provide syntax only; `reqif-rust` collects them and core resolves
profiles at join. Register project shorthand through each profile's `macros` list
of exact paths/bare names; the collector does not expand proc macros or resolve
imports or aliases. Unregistered attribute candidates and their argument errors
are ignored at join. See the [Rust authoring guide](../reqif-rust/README.md).

Project proc macros can parse their single legacy string/path argument using
`reqif_syntax::Target` and emit
`#[reqif_macros::trace(profile = "implementation", target = #lit)] #item`.
Profile names have no built-in implementation/test semantics in `trace`.
The concrete [coverage demo macros](../../examples/coverage-demo/macros/src/lib.rs)
accept one string literal, forward to `demo-implements` / `demo-tests`, and leave
application items unchanged except that its project-owned `tests` also adds Rust's
`#[test]` attribute.

## Shared Parser

`reqif-syntax` publicly exposes these `syn::parse::Parse` types:

- `AttributeFields(pub Vec<Field>)` parses equals fields and nested parentheses.
- `Field { pub key: String, pub value: Value }` and
  `Value { pub kind: ValueKind, pub span: proc_macro2::Span }` retain generic data.
- `ValueKind` has `String(syn::LitStr)`, `Boolean(bool)`, `Integer(i64)`,
  `Float(f64)`, `Table(Vec<Field>)`, and `Array(Vec<Value>)` variants.
- `AttributeFields::id(&self) -> syn::Result<&syn::LitStr>` checks exactly one
  string ID without consuming or cloning the parsed fields. Parsing alone does
  not require an ID; other duplicates and unknown declaration keys are retained
  for later validation.
- `TraceArgs { pub profile: syn::LitStr, pub target: Target }` validates the
  complete trace argument contract.
- `Target` has `Identifier(syn::LitStr)` and `Symbol(syn::Path)` variants.
- Legacy `Fields(pub Vec<Field>)` continues to parse colon fields unchanged.

## Compatibility

`reqif!`, `implements`, and `tests` are deprecated compatibility APIs, documented
as such without Rust deprecation warnings. Their existing behavior is retained:
`reqif! { id: "R", ... }` expands to a `reqif_core::Requirement` expression;
`implements` and `tests` accept one path/string and return the item unchanged.
`tests` does not add `#[test]`. New code should prefer generic attributes with
project-owned profiles; the workspace collector supports this primary API.

The `requirements!` raw-TOML marker and `wrapper(field)` envelope attribute also
remain available. See [`reqif-rust`](../reqif-rust/README.md) for the existing
collector's supported syntax and loading boundaries.
