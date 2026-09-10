# Lua policy demo

This example runs a sandboxed, read-only Lua policy after the ReqIF resources
have loaded and joined successfully.

```sh
cargo run -p cargo-req -- --package reqif-lua-policy-demo check
cargo run -p cargo-req -- --package reqif-lua-policy-demo lua \
  examples/lua-policy-demo/report.lua
```

`policy.lua` is discovered through `package.metadata.req.policies`. It checks
requirement values and typed incoming relations. `report.lua` demonstrates an
explicit ad hoc query and is not run automatically.
