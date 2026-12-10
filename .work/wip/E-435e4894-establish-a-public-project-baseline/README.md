---
{
  "id": "E-435e4894",
  "kind": "epic",
  "title": "Establish a public project baseline",
  "status": "wip",
  "parent": null,
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "feature/E-435e4894-establish-a-public-project-baseline",
  "base_branch": "master"
}
---
# Establish a public project baseline

A prospective adopter needs a reproducible way to evaluate a limited ReqIF toolchain. Workspace tests, Clippy, formatting and Rustdoc pass on the review machine, but the documented mdBook build fails on mdBook 0.5.4. Green workspace checks do not establish publishability.

## Scope and delivery

Start with the book build, then exercise the guide from a fresh checkout and audit release prerequisites. Treat the book, AGENTS.md and requirements corpus as claims to check against maintained entry points and tests. Preserve the legacy TOML fixture used by tests.

## Acceptance criteria

- [ ] A new user builds the book, validates a minimal document, and exports an example using the advertised checkout workflow.
- [ ] Release prerequisites and open owner decisions are recorded with evidence; the public guide identifies the supported profile.
