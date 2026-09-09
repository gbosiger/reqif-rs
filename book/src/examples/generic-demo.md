# Generic Demo

`examples/generic-demo` demonstrates the smallest Rust authoring surface:

- `document.toml` provides the explicit header.
- `requirements.toml` provides defaults and shared types.
- `src/lib.rs` declares two objects and one typed relation through Rustdoc fences.
- The application crate has no ReqIF dependency or project macro crate.

Run it from the workspace root:

```sh
cargo run -p cargo-req -- --package reqif-generic-demo check
cargo run -p cargo-req -- \
  --package reqif-generic-demo \
  export --format xml --output target/generic-demo.reqif
```

The joined document contains three resources, two `SpecObject`s, one
`SpecRelation`, and nineteen nodes.
