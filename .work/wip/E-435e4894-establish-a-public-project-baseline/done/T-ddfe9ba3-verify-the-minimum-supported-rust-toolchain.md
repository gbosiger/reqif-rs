---
{
  "id": "T-ddfe9ba3",
  "kind": "task",
  "title": "Verify the minimum supported Rust toolchain",
  "status": "done",
  "parent": "E-435e4894",
  "depends_on": [
    "T-82487d68"
  ],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Verify the minimum supported Rust toolchain

Tell library and CLI adopters the minimum supported Rust version based on tested behavior.

## Scope

The locked Linux x86-64 graph rejects Rust 1.87 and has a CLI dependency floor of 1.91; the core floor can differ. The successful 1.99.1 run is a baseline. Evaluate which crates and platforms share an MSRV, then test the candidate versions rather than inferring them from dependencies alone.

## Acceptance criteria

- [x] The declared `rust-version` matches a passing, reproducible build and test configuration for its package or workspace.
- [x] CI exercises the agreed minimum and stable configurations.

## Verification

The selected workspace floor is Rust 1.91. All 15 package manifests inherit it.
On Linux x86-64, an isolated Rust 1.91.0 toolchain passed
`cargo +1.91.0 test --workspace --locked --offline` with the declarations in
place. Stable formatting, Clippy, tests, Rustdoc and mdBook passed locally.
The workflow tests the locked workspace on 1.91.0 and stable. Hosted CI and
other platforms were not verified.


## Acceptance record

2026-12-08T20:41:22+00:00 — agent: Isolated Linux x86-64 Rust 1.91.0 passed the locked workspace test after manifest edits. Independent agent confirmed all 15 inherited versions, the unchanged lockfile and valid dedicated minimum-Rust CI job alongside stable.
