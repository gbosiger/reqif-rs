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

The demo configures [`generated/rules.toml`](generated/rules.toml) in
`[package.metadata.req]`. Its rules use the same
[TOML policy engine](../../book/src/reference/policies.md) as any other project.
After the ReqIF document joins, `check`, `export`, and `index` enforce the
pinned required and optional fields, ID patterns and
part counts, linked-ID patterns, graph predicates, and wording checks. A
violation fails validation with the rule, subject identifier, and source
location. For example, changing `tool_req__resource_loader` to
`safety = "UNRECOGNIZED"` fails `s-core.option.safety.tool_req`. Each selected root
runs the policies of its own assembled document.

The generator translates all 331 authored policy entries into 525 effective
cases and emits 22 companion counts for required links. Checks on linked **IDs**
remain separate from counting links. Graph predicates check each endpoint.
No outgoing relations means an empty link list; unresolved references fail
join. Standalone checks outside the pinned policy file, such as the hard-coded
ID length limit, are outside this demo.

Run the Lua policy independently on the same project:

```sh
cargo run -p cargo-req -- --package reqif-s-core-demo \
  lua examples/s-core-demo/policy.lua --data examples/s-core-demo/generated/policy.json
```

For automatic Lua validation instead of TOML, set
`policies = [{ script = "policy.lua", data = "generated/policy.json" }]`
in the demo manifest. Both paths are relative to that manifest.

## Probe the upstream policy

`policy_probe.py` runs the pinned upstream field, ID-part, link, graph, and
wording callbacks against small fixtures and writes a per-rule JSON report.
It accounts for 331 authored policy entries in `generated/policy.json` and
525 effective cases. The probe can also compare the rule, subject, and
number of violations from all three evaluators on the same ReqIF fixtures,
without building a Sphinx project. It checks that both CLI paths report
the original byte range of each subject in the YAML source.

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

To validate an exported S-Core document independently through the pinned
Python evaluator, give the probe `--reqif FILE`. It records the document's
violations by rule and subject and exits unsuccessfully if there are any.
For a document that may violate policy, use explicit inputs to do a
structural export for comparison:

```sh
cargo run -p cargo-req -- export --output "$scratch/score.reqif" \
  --input examples/s-core-demo/document.toml \
  --input examples/s-core-demo/generated/profile.toml \
  --input examples/s-core-demo/requirements.toml \
  --input examples/s-core-demo/src/lib.rs
PYTHONPATH="$scratch/imports" "$scratch/venv/bin/python" \
  examples/s-core-demo/policy_probe.py "$scratch/docs-as-code-$pin" \
  --reqif "$scratch/score.reqif"
```
