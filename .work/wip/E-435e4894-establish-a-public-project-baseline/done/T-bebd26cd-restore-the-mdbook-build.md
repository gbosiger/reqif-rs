---
{
  "id": "T-bebd26cd",
  "kind": "task",
  "title": "Restore the mdBook build",
  "status": "done",
  "parent": "E-435e4894",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Restore the mdBook build

Restore the root README's book build for contributors. On mdBook 0.5.4 `mdbook build` rejects `book.toml` because `[book].multilingual` is no longer accepted.

## Scope

Keep the book's source, output directory and repository links. Validate with the installed mdBook and use a temporary output directory when comparing the generated pages.

## Acceptance criteria

- [x] `mdbook build` succeeds from the repository root on mdBook 0.5.4.
- [x] The output contains the introduction, getting-started guide and reference pages.

## Handoff

Ready for independent agent review in `/home/gbo/Projects/reqif-rs` on
`feature/E-435e4894-establish-a-public-project-baseline` (base `master`).
The epic is WIP; this task is in review.

The implementer removed only `[book].multilingual` from `book.toml`. Running
`mdbook build` from the checkout with mdBook 0.5.4 succeeded. The implementer
checked that `index.html`, `getting-started.html`, `reference/index.html`,
`reference/cli.html` and `examples/generic-demo.html` were nonempty under
`target/book`. `git diff --check -- book.toml` passed. Other mdBook versions
were not tested.

Reviewer: inspect `git diff -- book.toml`, rebuild to a clean output directory
and check the generated pages. The pending toolkit and board installation is
separate from the one-line source change.


## Acceptance record

2026-12-08T20:33:27+00:00 — agent: Independent reviewer inspected the one-line diff and rebuilt with mdBook 0.5.4 into a fresh output directory. Introduction, getting started, all reference pages and Generic Demo rendered; repository and edit links are present. git diff --check HEAD -- book.toml passed.
