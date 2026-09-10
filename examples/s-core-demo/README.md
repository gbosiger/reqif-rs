# Eclipse S-Core profile demo

This example generates an ordinary ReqIF profile from the complete pinned
Eclipse S-Core metamodel and uses generated syntax-only Rust attributes for a
tool requirement and its verifying testcase.

Regenerate checked-in artifacts with:

```sh
cargo run -p s-core-xtask -- generate
cargo run -p s-core-xtask -- check
```

Validate the assembled ReqIF document with:

```sh
cargo run -p cargo-req -- --package reqif-s-core-demo check
```

`generated/policy.json` preserves upstream regexes, link targets, graph checks,
and other policy metadata. ReqIF core validation checks the generated structural
profile and typed links; S-Core semantic policy enforcement remains a separate
validation layer.
