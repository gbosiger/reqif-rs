# reqif-lua

`reqif-lua` evaluates sandboxed, read-only Lua policies over a validated
`reqif-core::store::Store`.

```rust
use reqif_lua::LuaPolicy;

let diagnostics = LuaPolicy::new("policy.lua", script).run(&store)?;
```

Each run creates a fresh vendored Lua 5.4 VM with filesystem, process, package,
debug, and dynamic-code access removed. Limits apply to the Lua allocator and
the sampled VM instruction hook. Once the hook detects budget exhaustion, the
run cannot return diagnostics successfully. Rust-side snapshots, JSON parsing,
regex work, and diagnostics are outside these budgets, and there is no wall-clock
deadline. `print` is disabled by default and can be enabled for an explicit
query command with `with_print(true)`.

Lua receives API version `reqif.api_version == 1` and these functions:

- `reqif.find(identifier)`
- `reqif.objects(optional_type_identifier)`
- `reqif.relations(optional_type_identifier)`
- `reqif.value(entity_or_identifier, definition_identifier)`
- `reqif.incoming(identifier, optional_relation_type)`
- `reqif.outgoing(identifier, optional_relation_type)`
- `reqif.regex(pattern)` returns a matcher in Rust regex syntax
- `reqif.report{severity, rule, message, subject, related}`

Use `LuaPolicy::run_with_json(&store, json)` to make parsed JSON available as
`reqif.data` without giving the script access to files.

Snapshots contain identifiers rather than arena-local `NodeId`s. Scripts cannot
alter the validated store. See the [Lua policy reference](../../book/src/reference/lua.md)
for report field types and execution semantics.
