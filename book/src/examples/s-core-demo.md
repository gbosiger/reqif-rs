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
After validation, the demo's configured Lua policy reads the generated
`policy.json` and enforces the pinned field, ID, link, graph, and wording rules.
For example, `safety = "UNRECOGNIZED"` on `tool_req__resource_loader` fails the
project check with the rule and its Rust source location. The S-Core rules run
only for documents configured to use them. The demo README describes the paired
tests against the upstream evaluator and the rules outside this policy file.
