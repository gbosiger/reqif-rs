# Lua Policy Demo

`examples/lua-policy-demo` contains a compact ReqIF document and a project policy
that requires every requirement to have status `valid` and incoming verification
evidence.

```sh
cargo run -p cargo-req -- --package reqif-lua-policy-demo check
cargo run -p cargo-req -- --package reqif-lua-policy-demo lua \
  examples/lua-policy-demo/report.lua
```

The first command discovers `policy.lua` from Cargo metadata. The second skips that
hook and runs `report.lua` as an ad hoc read-only query.
