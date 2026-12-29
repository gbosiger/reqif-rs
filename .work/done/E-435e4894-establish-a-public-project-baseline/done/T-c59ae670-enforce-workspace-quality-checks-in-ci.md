---
{
  "id": "T-c59ae670",
  "kind": "task",
  "title": "Enforce workspace quality checks in CI",
  "status": "done",
  "parent": "E-435e4894",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Enforce workspace quality checks in CI

Give maintainers a single pull-request check for the workspace and its public documentation.

## Scope

Automate the existing development checks on stable Rust in GitHub Actions: formatting, locked tests, Clippy, Rustdoc and the book build on mdBook 0.5.4. Use read-only permissions. An MSRV matrix requires a separately verified support decision.

## Acceptance criteria

- [x] GitHub can run the workflow for PRs and pushes to `master`; the commands match the local development guide.
- [x] The commands are verified locally, and the handoff distinguishes local checks from hosted workflow execution.

## Verification

Formatting, locked tests, Clippy, Rustdoc with warnings denied, and the book
build with the installed mdBook 0.5.4 passed locally. The workflow pins the same
mdBook version and has read-only repository permissions. GitHub-hosted execution
has not been observed; this checkout was not pushed.


## Acceptance record

2026-12-08T20:38:29+00:00 — agent: Independent reviewer parsed the GitHub Actions YAML, checked trigger/job/permissions and bash syntax, compared the development guide, and rebuilt the book. All workspace commands passed locally; hosted execution is unverified.
