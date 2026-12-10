---
{
  "id": "T-cefd5e48",
  "kind": "task",
  "title": "Define portability of generated annotation IDs",
  "status": "done",
  "parent": "E-a7e9b086",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Define portability of generated annotation IDs

A team comparing exports from different checkouts needs a clear contract for annotation object IDs, relation IDs and evidence paths.

## Scope

Compare two copies of the same workspace. The CLI supplies a locator path in `crates/cargo-req/src/main.rs`, while annotation lifting in `crates/reqif-core/src/authoring.rs` builds ID evidence from the diagnostic source path. Check both default and prefixed object IDs, generated relations and configured evidence values. Decide before changing hashes or published identifiers.

## Acceptance criteria

- [x] Reproducible two-checkout comparison identifies which fields change and why.
- [x] The chosen path and migration contract is recorded in the provenance reference, with a follow-up ticket if implementation changes are required.

## Decision and evidence

Preserve the current identity algorithm. The source path is part of the existing
ID contract and silently switching to the navigation locator would rename
existing objects and relations. Document the distinction in
`book/src/reference/provenance.md`. If portable IDs are needed for file-backed
consumers, design an explicit logical identity path with the old hash inputs
as the default; enabling it would be an opt-in migration. Avoid overloading
the locator setting or changing configured evidence as a side effect.

With the same CLI binary, export `--package reqif-coverage-demo` from two
directories populated with `git archive 44291d2`. Compare the
`SPEC-OBJECT`, `SPEC-RELATION`, and `ALTERNATIVE-ID` identifiers. The named
objects and navigation locators are identical, but all three generated
relation IDs differ. Then remove `id_prefix` from the implementation profile,
give its object type a string key, and select that key as `evidence`. Repeat:
the implementation `C_<uuid>` differs and each evidence value names that
checkout's absolute path and the same lexical Rust item.


## Acceptance record

2026-12-09T10:54:33+00:00 — agent: Independent reviewer repeated the two-checkout comparison, verified generated IDs/evidence differences and stable locators, and confirmed the clarified migration contract preserves existing IDs by default.
