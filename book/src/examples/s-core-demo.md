# Eclipse S-Core Demo

`examples/s-core-demo` derives an ordinary ReqIF profile from the complete pinned
Eclipse S-Core docs-as-code metamodel. The source revision and SHA-256 are recorded
under `examples/s-core-demo/upstream`.

The deterministic generator emits:

- ReqIF object types and owner-specific attribute definitions for every need type
- ReqIF relation types and declaration link mappings for every link name
- Syntax-only Rust declaration macros for every need type
- Generic TOML policy rules and lossless JSON data for the alternative Lua policy

The example declares a `tool_req` and a `testcase` beside Rust code. The testcase's
`fully_verifies` field creates a typed relation to the requirement.

```sh
cargo run -p s-core-xtask -- generate
cargo run -p s-core-xtask -- check
cargo test -p s-core-xtask -p reqif-s-core-demo
cargo run -p cargo-req -- --package reqif-s-core-demo check
```

ReqIF validation enforces the generated structure, ownership, datatypes, and links.
After validation, the demo runs `generated/rules.toml` through the same
[generic policy engine](../reference/policies.md) as other projects. It
enforces the pinned field, ID, link, graph, and wording rules.
For example, `safety = "UNRECOGNIZED"` on `tool_req__resource_loader` fails the
project check with the rule and its Rust source location. The S-Core rules run
only for documents configured to use them. To run the parallel Lua policy:

```sh
cargo run -p cargo-req -- --package reqif-s-core-demo \
  lua examples/s-core-demo/policy.lua --data examples/s-core-demo/generated/policy.json
```

The [demo README](https://github.com/gbosiger/reqif-rs/blob/master/examples/s-core-demo/README.md#probe-the-upstream-policy)
shows how to validate an exported document with the pinned Python evaluator
and how to compare TOML, Lua, and Python on the same fixtures.
