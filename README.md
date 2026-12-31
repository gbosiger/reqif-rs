# reqif-rs

An early ReqIF 1.2 toolchain for authoring, validating, querying, and exchanging
requirements in Rust projects. The supported workflow combines compact TOML or
YAML, declarations in Markdown or Rustdoc, and ReqIF XML behind the `cargo req`
command.

```sh
cargo run -p cargo-req -- --package reqif-generic-demo check
cargo run -p cargo-req -- \
  --package reqif-coverage-demo \
  export --format xml --output target/coverage-demo.reqif
```

The validated profile is deliberately limited. Unsupported ReqIF content is
rejected rather than silently discarded, and successful validation is not a claim
of complete ReqIF or XSD conformance.

## Documentation

- [Introduction](book/src/README.md)
- [Getting started](book/src/getting-started.md)
- [Authoring with TOML, YAML, Markdown, and Rust](book/src/authoring/README.md)
- [Cargo workspace discovery](book/src/workspace-discovery.md)
- [CLI reference](book/src/reference/cli.md)
- [Rust library quickstart](book/src/reference/querying.md#library-quickstart)
- [Loading and parser architecture](book/src/internals/README.md)
- [Examples](book/src/examples/README.md)

Versioned releases are distributed as Git tags. Use the same tag for the
CLI and library crates. If the repository requires authentication, configure
Git access before running the tagged Cargo commands.

Build the complete book with [mdBook](https://rust-lang.github.io/mdBook/):

```sh
mdbook serve --open
```

## Workspace

- `reqif-core`: schema metadata, resource construction, validation, and queries
- `reqif-toml`: compact and structural TOML input
- `reqif-yaml`: strict compact YAML input
- `reqif-md`: YAML-backed declarations extracted from Markdown fences
- `reqif-rust`: Rustdoc declarations and configured project annotations
- `reqif-policy`: declarative TOML validation rules
- `reqif-lua`: sandboxed read-only policy and query scripts
- `reqif-xml`: ReqIF XML input and output
- `cargo-req`: CLI for discovery, validation, policy, XML export, and SQLite indexing and queries

## Development

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
```

See [CONTRIBUTORS.md](CONTRIBUTORS.md) for project contributors.

## License

Project-owned material is available under either the [MIT license](LICENSE-MIT)
or the [Apache License 2.0](LICENSE-APACHE), at your option. The vendored
[S-Core metamodel and derived artifacts](examples/s-core-demo/upstream/README.md),
[Worktree Tickets toolkit](.workkit/LICENSE), and
[Rust skill](.agents/skills/rust-best-practices/LICENSE) retain their own terms.
