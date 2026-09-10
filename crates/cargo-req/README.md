# cargo-req

`cargo-req` discovers project requirement resources, validates the assembled ReqIF
document, runs configured Lua policy, and exports ReqIF XML.

```sh
cargo req --package my-package check
cargo req --package my-package export --format xml --output requirements.reqif
cargo req check --input requirements.toml --input src/lib.rs
cargo req --package my-package lua scripts/report.lua
```

`--input` overrides Cargo metadata discovery. Without it, configure package roots,
ordered files, Lua policies, source scanning, and included workspace fragments through
`[package.metadata.req]`.

The CLI accepts `.toml`, `.rs`, `.reqif`, and `.xml` resources. After core model
validation, `check` and `export` run metadata-configured Lua policies. The `lua`
subcommand skips those policies and runs one explicit script for ad hoc queries.
Project tests remain separate. Export to a file uses temporary-file persistence and
rejects output paths that alias an input or policy.

See the book for the complete [CLI reference](../../book/src/reference/cli.md) and
[workspace discovery rules](../../book/src/workspace-discovery.md).

Run the CLI integration tests with:

```sh
cargo test -p cargo-req
```
