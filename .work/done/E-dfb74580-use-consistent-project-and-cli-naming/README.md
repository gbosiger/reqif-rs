---
{
  "id": "E-dfb74580",
  "kind": "epic",
  "title": "Use consistent project and CLI naming",
  "status": "done",
  "parent": null,
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "feature/E-dfb74580-use-consistent-project-and-cli-naming",
  "base_branch": "master"
}
---
# Use consistent project and CLI naming

A reader should find the same project name in the repository and the book,
and know which command to install and run.

## Scope and delivery

Use `reqif-rs` for the project, `cargo-req` for the package and binary, and
`cargo req` for the Cargo subcommand. Align first-party tool metadata on newly
generated and example documents. Preserve the existing requirements corpus
identifier, generated ID compatibility, and standard ReqIF terminology.

## Acceptance criteria

- [x] The book, README, and example commands agree on naming, describe current
  policy and indexing capabilities, and point to runnable examples.
- [x] Current demo exports and generated headers identify `cargo-req` while
  established generated identities and existing authored headers remain valid.

## Verification

The rendered mdBook uses `reqif-rs` in the title and contains no old project
branding. The book and README distinguish the package and binary `cargo-req`
from the Cargo subcommand `cargo req`. All four demo roots passed `check`,
exported and reloaded with both tool IDs set to `cargo-req`, and were indexed
together. The two tracked XML examples still load with their original object
IDs. The header test verifies both the new default and preservation of explicit
legacy tool metadata. The generated UUID reference test and all 276 workspace
tests and doctests passed on stable Rust and Rust 1.91; strict Clippy and
rustdoc also passed.


## Acceptance record

2026-12-31T11:15:32+00:00 — agent: Reviewed book and README naming, checked the rendered book, confirmed all demo exports report cargo-req and reload, verified preserved explicit header values and stable generated IDs, and ran both workspace test suites, strict lints and rustdoc. Re-ran S-Core three-way parity.
