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

The demo opts into `policy.lua` with `generated/policy.json` as its rule data
in `[package.metadata.req]`. After the ReqIF document joins, `check` and
`export` enforce the pinned required and optional fields, ID patterns and
part counts, linked-ID patterns, graph predicates, and wording checks. A
violation fails validation with the rule, subject identifier, and source
location. For example, changing `tool_req__resource_loader` to
`safety = "UNRECOGNIZED"` fails `s-core.option.safety`. Each selected root
runs the policies of its own assembled document.

The adapter checks linked **IDs** as the pinned upstream does. It projects
no outgoing relations to an empty Sphinx-Needs link list; unresolved ReqIF
references fail join before policy execution. The adapter implements the
pinned rule forms and rejects unsupported configuration entries. Standalone
upstream checks outside the policy file, such as the hard-coded ID length
limit, are outside this demo.

## Probe the upstream policy

`policy_probe.py` runs the pinned upstream field, ID-part, link, graph, and
wording callbacks against small fixtures and writes a per-rule JSON report.
It accounts for 331 authored policy entries in `generated/policy.json` and
525 effective cases. The probe can also compare upstream violations with
the configured `cargo req check` on the same fixtures, without building a
Sphinx project.

From the ReqIF workspace root, prepare an isolated environment:

```sh
scratch=$(mktemp -d)
pin=40d544022a5fb0ff7c72cb5b3912d9c01d034b0e
curl -fsSL "https://codeload.github.com/eclipse-score/docs-as-code/tar.gz/$pin" \
  -o "$scratch/upstream.tar.gz"
tar -xf "$scratch/upstream.tar.gz" -C "$scratch"
uv venv "$scratch/venv"
uv pip install --python "$scratch/venv/bin/python" \
  sphinx==9.1.0 sphinx-needs==8.3.1 ruamel.yaml==0.19.1 \
  bazel-runfiles==2.3.2 jsonschema-rs==0.37.4

# Expose the installed runfiles module under the path used by upstream Bazel imports.
mkdir -p "$scratch/imports/python"
printf 'from runfiles.runfiles import Runfiles\n' > "$scratch/imports/python/runfiles.py"
PYTHONPATH="$scratch/imports" "$scratch/venv/bin/python" \
  examples/s-core-demo/policy_probe.py "$scratch/docs-as-code-$pin" \
  > "$scratch/policy-report.json"
```

The report separates authored entries from effective cases: S-Core applies
base options to each need type and derives missing ID patterns and default
ID part counts during loading. For the paired CLI comparison:

```sh
cargo build -p cargo-req
PYTHONPATH="$scratch/imports" "$scratch/venv/bin/python" \
  examples/s-core-demo/policy_probe.py "$scratch/docs-as-code-$pin" \
  --cargo-req "${CARGO_TARGET_DIR:-target}/debug/cargo-req" \
  > "$scratch/cli-parity-report.json"
```
