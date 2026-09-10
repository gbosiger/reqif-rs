# Eclipse S-Core Demo

`examples/s-core-demo` derives an ordinary ReqIF profile from the complete pinned
Eclipse S-Core docs-as-code metamodel. The source revision and SHA-256 are recorded
under `examples/s-core-demo/upstream`.

The deterministic generator emits:

- ReqIF object types and owner-specific attribute definitions for every need type
- ReqIF relation types and declaration link mappings for every link name
- Syntax-only Rust declaration macros for every need type
- Lossless JSON policy metadata containing all other upstream fields

The example declares a `tool_req` and a `testcase` beside Rust code. The testcase's
`fully_verifies` field creates a typed relation to the requirement.

```sh
cargo run -p s-core-xtask -- generate
cargo run -p s-core-xtask -- check
cargo test -p s-core-xtask -p reqif-s-core-demo
cargo run -p cargo-req -- --package reqif-s-core-demo check
```

ReqIF validation enforces the generated structure, ownership, datatypes, and links.
The generated `policy.json` is the input for a separate S-Core semantic validator;
the CLI does not claim that core validation enforces upstream regex, wording,
graph, or endpoint policies.
