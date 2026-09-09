# Coverage Demo

`examples/coverage-demo` combines three documented requirements with project-owned
`implements` and `tests` attributes. Its macro crate validates local syntax and
preserves application items; ReqIF types and relation mappings remain in TOML.

The resulting graph contains:

- Three requirement objects
- `IMPL-FN-ADD` and one typed implementation relation
- `TST-ADDS_WITHOUT_OVERFLOW` and two typed test relations
- Fifteen source locators: seven from TOML and eight from Rust

Marker-free `tests/policy.rs` is parsed during discovery but omitted from the joined
document. The final document has three resources and thirty-six nodes.

The custom policy follows resolved relation type, source, and target associations.
It requires implementation/test source types and requirement-typed targets. Core
validation rejects missing endpoints; policy rejects valid-but-unwanted project
types. CLI `check` does not execute this policy.

Run the example and its policy:

```sh
cargo test -p reqif-coverage-demo-macros -p reqif-coverage-demo
cargo run -p cargo-req -- --package reqif-coverage-demo check
```
