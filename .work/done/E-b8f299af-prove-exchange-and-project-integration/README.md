---
{
  "id": "E-b8f299af",
  "kind": "epic",
  "title": "Prove exchange and project integration",
  "status": "done",
  "parent": null,
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "feature/E-b8f299af-prove-exchange-and-project-integration",
  "base_branch": "master"
}
---
# Prove exchange and project integration

A team sharing requirement fragments between packages and tools needs predictable discovery, policy feedback and interchange.

## Scope and delivery

Review XML, Lua policy, and CLI as separate boundaries, then exercise the assembled workflow. Use external XML evidence where available and include deliberate failure cases. Keep claims limited to the supported ReqIF profile.

## Acceptance criteria

- [x] An independent Cargo workspace can assemble explicit fragments, apply policy and exchange a validated document while preserving selected typed relationships.
- [x] Review evidence distinguishes behavior proved by internal round trips from behavior checked against independent sources.

## Integration verification

The final production branch was checked against `master` at `v0.1.1`. A new
Cargo workspace used a `controller` root, an explicit `common` include,
a scanned Rust declaration, and a Cargo dependency with deliberately invalid
requirement input. Only the root and its explicit include participated.
`cargo req --package controller --jobs 1 check` reported three resources,
three objects and three Lua policies. Export with one and three workers
produced identical XML and warnings, with policy order workspace, root and
include. After reimport, the `LINK` relation connected `SHARED` to `ROOT` with
type `REFINES`; an added policy error left the existing output unchanged.
T-c4b55727 and S-2591e3c2 record the CLI workflow and regression coverage.

Internal reimport checked typed model behavior. Separately, `xmllint --nonet`
checked the external workspace export and the supported input/output fixtures
against the pinned Eclipse RMF schema mirror recorded in T-ba922a9f. The
three derived namespace variants produced byte-identical exports. The wrong
concrete reference fixture passed XSD but failed model validation, confirming
the additional semantic check in T-d38fc680. Lua policy isolation and
reporting evidence is in T-24f8ed14. Workspace tests on stable and Rust 1.91,
strict Clippy, formatting, Rustdoc and mdBook all passed.

Independent review passed 166 tests and repeated the pinned RMF checks,
including preservation of all 11 reference tag/ID pairs per namespace
fixture and rejection of the schema-valid wrong-kind reference. The reviewer
found no blocking issues in the production diff. Final integration targets
`master`, preserving this accepted record in history before archive cleanup.


## Acceptance record

2026-12-10T22:43:36+00:00 — agent: Independent branch review passed 166 tests and repeated the pinned Eclipse RMF checks without blocking findings. Fresh external workspace passed policy/discovery, schema-valid export, typed relation reimport and output preservation; full stable and Rust 1.91 workspace checks passed.
