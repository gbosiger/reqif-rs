# Generic Demo

`examples/generic-demo` demonstrates the smallest Rust authoring surface:

- `document.toml` provides the explicit header.
- `requirements.toml` provides defaults, shared types, and one requirement object.
- `src/lib.rs` declares two objects and one typed relation through Rustdoc fences.
- `source-hierarchy = true` generates a source view containing the package, TOML
  resource, Rust resource, and inline `addition` module.
- The application crate has no ReqIF dependency or project macro crate.

Run it from the workspace root:

```sh
cargo run -p cargo-req -- --package reqif-generic-demo check
cargo run -p cargo-req -- \
  --package reqif-generic-demo \
  export --format xml --output target/generic-demo.reqif
```

The joined document contains three resources, three authored requirement objects,
four generated source-group objects, one `SpecRelation`, one generated
`Specification`, seven hierarchy nodes, and thirty-nine nodes in total.
