---
{
  "id": "T-c4b55727",
  "kind": "task",
  "title": "Review cargo-req discovery and export contracts",
  "status": "done",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Review cargo-req discovery and export contracts

Review `cargo-req` as the normal entry point for an external Cargo workspace.

## Scope

Trace explicit inputs, metadata root/include ordering, source discovery, policy selection and output handling through `main.rs` and the CLI tests. Compare output and failure behavior with the CLI and workspace-discovery guides, including pre-existing output and path aliases.

## Verification

Discovery probes confirmed that explicit inputs bypass even a nonexistent
Cargo manifest, and `--input -` treats `-` as a file, not stdin. Configured
files precede scanning and canonical duplicates keep the first path. Includes
traverse depth-first in listed order: a diamond `root -> [right, left]`,
with both branches including `shared`, loads `root, right, shared, left` once
each. Policies follow the same traversal after workspace policies, and a
later root's join failure suppresses all policy execution and check output.
`--workspace` visits marked roots by manifest path; repeatable `--package`
uses argument order. Without marked roots, `--workspace` falls back to the
legacy aggregate.

Two discovery gaps are tracked separately: selecting conflicting options on
opposite sides of the subcommand bypasses Clap's conflict check (T-7849243a);
an ordinary, unregistered Rust attribute can make the first marker-free
resource survive when generating the source hierarchy (T-7d04f515).
Cargo build-script targets are excluded from target discovery, but a build
script under `src` can still be found by the physical scan. A metadata table
containing only `sources = false` still needs an additional accepted key such
as `files = []`; this legacy validation is recorded in T-6d8086c9.

The integration test `metadata_workspace_exports_cross_package_relation_and_preserves_output_on_policy_error`
builds an external workspace, asserts the exported relation's resolved type and
endpoints on reimport, and checks that a policy rejection preserves output bytes.
An independent scratch workspace used a `controller` root with an authored
Rust item, an explicit `common` include, and a Cargo dependency with deliberately
invalid metadata-configured requirement input. `--package controller --jobs 1 check`
reported three resources, three objects, and three Lua policies. Export with
`--jobs 3` emitted the same warnings in workspace/root/include order on stderr,
and XML only on stdout. The XML passed the pinned RMF schema mirror used in
T-ba922a9f and reimported with `--input` without running metadata policies. The
included fragment's `REFINES` relation still connected `SHARED` to `ROOT`.
Adding a policy error then left the existing output byte-for-byte unchanged.
Invoking from another directory with `--manifest-path` and `lua SCRIPT` still
loaded the workspace, printed the queried ID `SHARED`, and skipped the failing
metadata policy. File export to a symlink targeting `common/common.lua`
rejected the output alias and left the symlink intact.

Single-root publication uses a flushed temporary file and atomic persistence.
`failed_validation_or_serialization_preserves_output` exercises existing-file
preservation and temporary-file cleanup; `output_cannot_alias_input` checks
canonical alias rejection. The contract is about paths, not hard-link identity
or concurrent filesystem changes.

Multi-root reproduction on `7f0c977`: define marked roots `a` and `z`, give
each a headerless compact resource that generates its own header, and prefill an
existing directory with `a.reqif` and `z.reqif` sentinel contents. With a
`[reqif.defaults]` title of `"invalid \u0001 title"` in `z`, both roots join;
`--workspace export --output DIR` fails XML serialization after replacing
`a.reqif`. With the title restored and `z.reqif` symlinked to a configured
input, alias rejection likewise occurs after replacing `a.reqif`. T-1e276878
tracks staging and flushing all roots before publication. Atomic replacement
remains per file. As controls, a policy error in `z` left both sentinels intact
and multi-root export without an output directory rejected stdout with zero
output bytes.

## Acceptance criteria

- [x] The review records which behaviors are stable enough to document, with reproducible checks and scoped tickets for concrete gaps.

Independent review repeated the external workspace exchange and policy
failure, verified the discovery ordering and join gates, and reproduced both
discovery gaps. T-1e276878 contains the multi-root export fix.


## Acceptance record

2026-12-10T21:48:35+00:00 — agent: Independent review reproduced discovery ordering and join gates, schema-validated external workspace export with the typed relation intact, policy failure preservation, and both follow-up discovery defects.
