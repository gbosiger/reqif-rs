---
{
  "id": "S-75d88cad",
  "kind": "story",
  "title": "Run the pinned S-Core policies in the project check",
  "status": "done",
  "parent": "E-e08c1d24",
  "depends_on": [
    "T-4363953e"
  ],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Run the pinned S-Core policies in the project check

A maintainer of `reqif-s-core-demo` wants the normal project check to enforce
the S-Core policies bundled with that project. A document can be structurally
valid ReqIF and still have an invalid S-Core `safety` value or link.

## Behavior

Opt the S-Core demo into its [pinned policy set](../../../../examples/s-core-demo/generated/policy.json)
in project metadata. `cargo req --package reqif-s-core-demo check` should
evaluate those policies against the current joined document and report
violations at their authored locations. Other project roots still use only
the policies configured for their assembled documents.

Use the pinned upstream evaluator and the coverage in T-4363953e as the
reference for the policy file, including inherited options and inferred
ID constraints. Use the shared rule API where it preserves behavior and a
project-specific check where it does not. Do not silently substitute resolved
endpoint types for S-Core's linked-ID patterns, or a count of matching links
for an assertion about every linked endpoint. Standalone upstream Python
checks outside the pinned policy set are outside this story.

## Acceptance criteria

- [x] The normal configured project check passes the unmodified S-Core demo
  and fails a copy with `tool_req__resource_loader.safety` changed from `QM`
  to `UNRECOGNIZED`, identifying the policy, requirement ID, and original
  source location.
- [x] The project policy accounts for the complete pinned set and its
  effective defaults. Paired fixtures compare violations with the upstream
  evaluator across fields, ID parts, links, graph predicates, and wording.
  Unsupported policy entries cause a configuration error rather than being
  ignored.
- [x] A different project root still passes its own check while the S-Core
  fixture fails, demonstrating that the policy is scoped to the opted-in
  project.

## Implementation and verification

The demo configures a project-owned `policy.lua` with the generated
`policy.json` as data. This uses the shared post-join Lua policy hook; the
story no longer depends on the declarative-rule or SQLite stories. Cargo
metadata associates each JSON file with one script. The VM receives parsed
data without filesystem access. `check` and `export` report each policy
violation as an error. File export protects the JSON input from an output
path alias in the same way it protects source and script inputs.

The upstream report accounts for 331 authored entries and 525 effective
cases. Its `--cargo-req` comparison exercised 36 objects and 23 relations
through project metadata and matched 32 upstream violations by rule and
subject, including all five graph checks and both wording checks. Python
3.13 and 3.14 produced byte-identical reports. An empty set of ReqIF edges
projects to an empty Sphinx-Needs link list; an unresolved reference fails
the join. The paired test exercises linked-ID matching even when a target's
declared type and ID pattern disagree.

The `s_core_demo_enforces_its_policy_only_for_its_root` CLI test passes the
unchanged demo, fails the mutated `safety` with the original Rust location,
and passes the unrelated root while the S-Core root is still invalid. It
also rejects an unsupported graph field and a wrong-shaped `graph_checks`
entry. The JSON-input regression verifies script-local data, compatibility
with path-only entries, and rejection of an export alias.

Validation passed: 267 workspace tests and doctests each on stable and Rust
1.91; strict workspace Clippy, Rustdoc, and Rust formatting; mdBook; Ruff
and Lua syntax checks; the S-Core generator's reproducibility check; the
actual `cargo req --workspace check`; and an XML export of the demo.

## Review

The review reran the [paired upstream comparison](../../../../examples/s-core-demo/README.md#probe-the-upstream-policy),
all 28 selected upstream tests, and the 267 workspace tests and doctests on
Rust 1.91. A separate set of 2,500 fixtures compared warnings by rule and
subject across all 50 need types, 391 effective field/ID patterns, and 77
link declarations. Those fixtures included valid values, terminal newlines,
invalid and missing values, ID parts, and mixtures of allowed and
disallowed linked IDs.

An invalid `safety` value blocked XML export and preserved an existing
destination byte for byte. Export also rejected a symlink pointing at the
policy JSON. The generated inputs still match the pinned revision.
The comparison covers the policy file, not standalone upstream Sphinx
checks.


## Acceptance record

2026-12-30T12:07:18+00:00 — agent: Review matched the pinned callbacks by rule and subject across 2,500 additional fixtures covering 391 effective field/ID patterns and all 77 link declarations. The paired comparison matched 32 violations including the graph and wording checks. All 28 selected upstream tests and 267 workspace tests passed. A failing policy preserved an existing XML export; a symlink alias could not overwrite the policy data.
