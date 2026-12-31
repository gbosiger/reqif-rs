# cargo-req

`cargo-req` discovers project requirement resources, validates the assembled ReqIF
document, runs configured policies, and exports ReqIF XML or a local SQLite index.

```sh
cargo req --package my-package check
cargo req --package my-package export --format xml --output requirements.reqif
cargo req --package my-package index --output requirements.sqlite
cargo req query --index requirements.sqlite get REQ-001
cargo req check --input requirements.yaml --input design.md --input src/lib.rs
cargo req --package my-package lua scripts/report.lua
```

`--input` overrides Cargo metadata discovery. Without it, configure package roots,
ordered files, [TOML rules](../../book/src/reference/policies.md) or Lua policies,
source scanning, and included workspace fragments through
`[package.metadata.req]`.

Set `source-hierarchy = true` on a selected root to generate a dedicated ReqIF
specification organized by package, physical TOML/YAML/Markdown/Rust resource,
and syntactic inline Rust module. This source view uses ordinary generated
`SpecObject`s and `SpecHierarchy` nodes; it does not perform Rust module resolution.

The CLI accepts `.toml`, `.yaml`, `.yml`, `.md`, `.rs`, `.reqif`, and `.xml`
resources. YAML uses the compact authoring model; Markdown extracts recognized
ReqIF fences and does not render prose. Marker-free Markdown is omitted. The
`sources = true` metadata option scans Rust only, so YAML and Markdown must be
listed in `files`. After core model validation, `check`, `export`, and `index` run
metadata-configured policies. The `lua` subcommand skips those policies and
runs one explicit script for ad hoc queries; `--data FILE` supplies optional
JSON data to that script. Project tests remain separate. File
export rejects output paths that alias an input or policy and writes and flushes
all temporary XML files before replacing any outputs. Each replacement is atomic;
if a later replacement fails, earlier files may already have been updated.

See the book for the complete [CLI reference](../../book/src/reference/cli.md) and
[workspace discovery rules](../../book/src/workspace-discovery.md).

Run the CLI integration tests with:

```sh
cargo test -p cargo-req
```
