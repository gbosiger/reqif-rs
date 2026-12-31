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
cargo install --locked --path crates/cargo-req
cargo req --package reqif-coverage-demo check
```

The installed binary can also be invoked directly as `cargo-req`.

To install version 0.1.3 from the Git tag instead of a checkout:

```sh
cargo install --locked --git https://github.com/gbosiger/reqif-rs.git --tag v0.1.3 cargo-req
```

If the repository requires authentication, configure Git credentials first.
Set `CARGO_NET_GIT_FETCH_WITH_CLI=true` to have Cargo use your Git CLI setup.
The book describes the current checkout; use a checkout build for commands
and policy features added after the tag.

## A Minimal Document

Create `requirements.toml` in a directory of your choice. The explicit `--input`
option does not require a Cargo project.

```toml
[reqif]
datatype = [{id = "DT-TEXT", kind = "string"}]
attribute-definition = [{id = "AD-TEXT", key = "text", datatype = "DT-TEXT"}]
spec-object-type = [{id = "SOT-REQ", attributes = ["AD-TEXT"]}]
spec-object = [{id = "REQ-001", type = "SOT-REQ", values = {text = "Users shall be able to log in."}}]
specification = [{id = "SPEC", children = ["REQ-001"]}]
```

Validate it, export it as XML, and read the export back:

```sh
cargo req check --input requirements.toml
cargo req export --input requirements.toml --output requirements.reqif
cargo req check --input requirements.reqif
```

Compact input supplies deterministic defaults, including a generated header and
epoch timestamps. Production documents can provide explicit defaults or a header.

`check` validates the [supported ReqIF profile](reference/supported-profile.md).
It does not run an XSD validator or establish conformance with all of ReqIF.
