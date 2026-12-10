---
{
  "id": "T-82487d68",
  "kind": "task",
  "title": "Audit release, packaging, and CI prerequisites",
  "status": "done",
  "parent": "E-435e4894",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Audit release, packaging, and CI prerequisites

Give the maintainer a release checklist grounded in actual Cargo packaging and clean-checkout checks.

## Scope

Inspect manifests, packaged contents, CI, toolchain compatibility, and third-party material in examples. `cargo package --list` reports missing package metadata for `cargo-req` and `reqif-core`. The workspace uses path-only inter-crate dependencies; verify what that means for the chosen distribution channel. Confirm licensing and distribution goals with the owner before changing them.

## Acceptance criteria

- [x] The handoff distinguishes checkout use, Git dependencies, and registry publication with evidence for each route.
- [x] It identifies packaging, licensing, MSRV and CI follow-ups with observable checks and explicit owner decisions where needed.

## Findings

| Route | Verified behavior |
|---|---|
| Checkout install | `cargo install --locked --offline --path crates/cargo-req` installed into a temporary prefix. The installed binary checked and exported documents from outside the repository. |
| Git dependencies | A separate Cargo project pinned `reqif-core`, `reqif-toml`, and `reqif-xml` to `a700f8119476d060ca7a1269923b1331e4adfab0` via the local Git repository. It joined two TOML fragments, followed a typed relation, and exported XML. This established Cargo compatibility, not a license grant or remote repository access. |
| Cargo registry | `cargo package -p reqif-core` built an archive; all 76 tests passed from an extracted copy. `cargo package -p cargo-req` refused to package path-only sibling dependencies. An install using the current lockfile succeeds but reports yanked `pin-project-lite 0.2.17`. Some adapter tests use workspace fixtures excluded from package archives. |

Rust 1.99.1 passed the locked all-target workspace check on Linux x86-64.
Rust 1.87.0 failed dependency checks: `cargo-platform 0.3.3` requires Rust
1.91; `time` and `time-core` require 1.88. These are dependency floors, not a
validated MSRV.

## Release prerequisites

- The owner selects the project's license and distro channel before publication. No
  project-wide license was found. The vendored S-Core input carries its upstream
  Apache-2.0 header, but the upstream LICENSE and NOTICE were not copied with it;
  cover the input and generated derivatives in the distribution inventory.
- If a registry release is selected, confirm package names, add version
  requirements to local library dependencies, replace the yanked lock entry,
  verify packaged fixtures, and dry-run packaging in dependency order.
- Choose candidate per-package or workspace minimum Rust versions by testing
  supported platforms and declaring only the verified `rust-version`. There was
  no checked-in CI; stable quality checks are tracked in T-c59ae670.


## Acceptance record

2026-12-08T20:38:28+00:00 — agent: Independent reviewer repeated the packaging checks, verified the locked yanked package and toolchain floors, confirmed S-Core input hash/license evidence, and inspected package-external test fixtures. Checkout install, extracted core tests and pinned Git integration were verified separately.
