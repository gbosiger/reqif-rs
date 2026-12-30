# Lua Policy Demo

`examples/lua-policy-demo` contains a compact ReqIF document and a project policy
that requires every requirement to have status `valid` and incoming verification
evidence.

```sh
cargo run -p cargo-req -- --package reqif-lua-policy-demo check
cargo run -p cargo-req -- --package reqif-lua-policy-demo lua \
  examples/lua-policy-demo/report.lua
```

The first command discovers [`rules.toml`](../reference/policies.md) from
Cargo metadata. It converts the two checks in `policy.lua` to TOML without
changing the policy outcomes. Change the status to `"draft"` or remove the
verification link to see the failing rule and source location. To run the
Lua version explicitly, pass `examples/lua-policy-demo/policy.lua` to `lua`.
The second command skips automatic validation policies and runs `report.lua`
as an ad hoc read-only query.
