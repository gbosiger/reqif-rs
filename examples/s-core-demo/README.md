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

## Probe the upstream policy

`policy_probe.py` runs the pinned upstream field, ID-part, link, graph, and
wording callbacks against small fixtures and writes a per-rule JSON report.
It accounts for 331 authored policy entries in `generated/policy.json` and
525 effective cases. This is a design assessment; the probe does not run
inside `cargo req check` or build a Sphinx project.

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
ID part counts during loading. That does not include standalone upstream
checks such as the hard-coded ID length limit.
