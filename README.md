# reqif-rs

Keep requirements close to the design docs, code, and tests they describe.
`reqif-rs` brings them together into a single document you can check, query, and
share with other requirements tools.

**What is ReqIF?** The Requirements Interchange Format is an open standard from
the Object Management Group (OMG). It lets tools exchange requirement text
together with stable IDs, custom fields such as priority or status, document
hierarchy, and links between requirements and other items.

## What you can do with `cargo req`

1. **Define what you want to track.** Create *SpecObjects* (individual records
   such as requirements or verification evidence), give them types with custom
   fields, organize them into specifications, and connect them with typed links.
2. **Collect requirements from different sources.** Use TOML or YAML for shared
   definitions and requirements, embed declarations in Markdown design docs or
   Rustdoc, and import existing ReqIF XML. List files explicitly or configure
   Cargo to gather them from workspace packages and scan opted-in Rust sources.
3. **Connect requirements to code and tests.** Map project attributes such as
   `#[implements("REQ-001")]` to typed trace links. Build a local SQLite index to
   look up a requirement, find where it was declared, and follow its links.
4. **Check and share the result.** Validate field types and references, apply
   project rules written in TOML or Lua, and export the assembled document as
   ReqIF XML.

## Try it

From this checkout, run the coverage example. It combines types defined in TOML,
requirements written in Rustdoc, and attributes that link those requirements to
implementation and test code:

```sh
cargo run -p cargo-req -- --package reqif-coverage-demo check
cargo run -p cargo-req -- \
  --package reqif-coverage-demo \
  export --format xml --output target/coverage-demo.reqif
```

Ready to write your own? [Start with a single requirement in TOML](book/src/getting-started.md#a-minimal-document).

`reqif-rs` supports a [subset of ReqIF 1.2](book/src/reference/supported-profile.md).
It rejects unsupported content, and validation does not establish full ReqIF or
XSD conformance.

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
