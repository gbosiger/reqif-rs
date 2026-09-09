# Getting Started

From the workspace root, validate one of the example document roots:

```sh
cargo run -p cargo-req -- --package reqif-generic-demo check
cargo run -p cargo-req -- --package reqif-coverage-demo check
```

Export the generic example as ReqIF XML:

```sh
cargo run -p cargo-req -- \
  --package reqif-generic-demo \
  export --format xml --output target/generic-demo.reqif
```

Install the Cargo subcommand from this checkout:

```sh
cargo install --path crates/cargo-req
cargo req --package reqif-coverage-demo check
```

The installed binary can also be invoked directly as `cargo-req`.

## A Minimal Document

Create a compact TOML file:

```toml
[reqif]
datatype = [{id = "DT-TEXT", kind = "string"}]
attribute-definition = [{id = "AD-TEXT", key = "text", datatype = "DT-TEXT"}]
spec-object-type = [{id = "SOT-REQ", attributes = ["AD-TEXT"]}]
spec-object = [{id = "REQ-001", type = "SOT-REQ", values = {text = "Users shall be able to log in."}}]
specification = [{id = "SPEC", children = ["REQ-001"]}]
```

Validate it directly:

```sh
cargo req check --input requirements.toml
```

Compact input supplies deterministic defaults, including a generated header and
epoch timestamps. Production documents can provide explicit defaults or a header.
