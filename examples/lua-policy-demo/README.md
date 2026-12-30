# Lua policy demo

This example checks required status and verification links after the ReqIF
resources have loaded and joined successfully.

```sh
cargo run -p cargo-req -- --package reqif-lua-policy-demo check
cargo run -p cargo-req -- --package reqif-lua-policy-demo lua \
  examples/lua-policy-demo/report.lua
```

`rules.toml` is configured through `package.metadata.req.policies` and is
equivalent to the two checks in `policy.lua`. Both Lua files can run through
the explicit `lua` command: `policy.lua` validates the document and
`report.lua` prints an ad hoc report.
