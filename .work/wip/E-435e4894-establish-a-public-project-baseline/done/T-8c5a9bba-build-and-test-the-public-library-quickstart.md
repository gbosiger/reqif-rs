---
{
  "id": "T-8c5a9bba",
  "kind": "task",
  "title": "Build and test the public library quickstart",
  "status": "done",
  "parent": "E-435e4894",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Build and test the public library quickstart

Give Rust developers a compile-checked starting point for using the library directly from their projects.

## Scope

Add a public example for `reqif_toml::load` that joins two fragments and queries a resolved relation. Document dependency selection from a pinned Git revision in the book and link it from the README. Keep this to the existing public API; decisions about the supported API and failure cases belong in the core epic.

## Acceptance criteria

- [x] `cargo test -p reqif-toml --doc --locked` exercises cross-file loading and a resolved relation.
- [x] The book explains which crates the example requires, their shared revision, and where to find the tested example.

## Verification

The implementer ran the new doctest, built Rustdoc with warnings denied and ran
`mdbook build`. The example also ran in a separate Cargo project using local Git
dependencies with the revision from the guide. Remote authentication and
registry availability were not tested.


## Acceptance record

2026-12-08T20:40:15+00:00 — agent: Independent agent ran the Rustdoc example and copied the exact snippet into a standalone Cargo project with the documented local Git URL substitution. cargo tree confirmed one reqif-core instance. The rendered mdBook anchor and example links were checked; SSH authentication was not tested.
