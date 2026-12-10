# Development

The workspace requires Rust 1.91 or later. CI tests the locked workspace on Rust
1.91.0 and stable on Linux.

Run the workspace quality checks from the repository root:

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo fmt --all -- --check
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
git diff --check
```

Run the coverage policy and application test directly when changing evidence
collection or relation behavior:

```sh
cargo test -p reqif-coverage-demo
```

Build or serve this guide with mdBook. CI builds it with mdBook 0.5.4:

```sh
mdbook build
mdbook serve --open
```

The local build output is `target/book`. Keep durable user documentation in this
book and crate READMEs as brief package entry points. `AGENTS.md` additionally owns
an exact legacy TOML fixture consumed by structural tests; preserve its first TOML
fenced block.

Contributors are listed in the repository's `CONTRIBUTORS.md`.
