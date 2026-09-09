# Coverage Demo

This example combines requirements declared in Rustdoc with project-owned
`implements` and `tests` attributes. Compact TOML defines the object types,
relation types, values, and exact attribute paths; application code has no ReqIF
runtime dependency.

Joining the demo produces five `SpecObject`s, three typed relations, thirty-six
nodes, and fifteen source locators. `tests/policy.rs` demonstrates a custom policy
over the validated store; CLI `check` does not run that policy or project tests.

```sh
cargo test -p reqif-coverage-demo-macros -p reqif-coverage-demo
cargo run -p cargo-req -- --package reqif-coverage-demo check
```

See the book's [coverage walkthrough](../../book/src/examples/coverage-demo.md) and
[annotation configuration](../../book/src/authoring/annotations.md).
