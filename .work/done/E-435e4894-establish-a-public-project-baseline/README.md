---
{
  "id": "E-435e4894",
  "kind": "epic",
  "title": "Establish a public project baseline",
  "status": "done",
  "parent": null,
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "feature/E-435e4894-establish-a-public-project-baseline",
  "base_branch": "master"
}
---
# Establish a public project baseline

A prospective adopter needs a reproducible way to evaluate a limited ReqIF toolchain. At the start of this epic the workspace tests, Clippy, formatting and Rustdoc passed, but the documented mdBook build failed on mdBook 0.5.4.

## Scope and delivery

Start with the book build, then exercise the guide from a fresh checkout and audit release prerequisites. Treat the book, AGENTS.md and requirements corpus as claims to check against maintained entry points and tests. Preserve the legacy TOML fixture used by tests.

## Acceptance criteria

- [x] A new user builds the book, validates a minimal document, and exports an example using the advertised checkout workflow.
- [x] Release prerequisites and open owner decisions are recorded with evidence; the public guide identifies the supported profile.

## Verification

S-507603d3 verified the guide, a clean checkout install, the minimal document
round trip outside any Cargo project, and the coverage and generic examples.
On the `v0.1.3` baseline, mdBook 0.5.4 built again, the installed CLI checked
and reimported the minimal document, and the generic example exported and
reimported successfully.

T-18328cfa records Git-tag distribution, project and third-party license
evidence, and the authenticated Git-tag CLI and library checks. The guide
links the supported profile and distinguishes semantic validation from full
ReqIF conformance. Repository visibility remains the maintainer's decision;
anonymous access is not yet verified.


## Acceptance record

2026-12-29T12:19:12+00:00 — agent: Independent authenticated v0.1.3 CLI verified the guide minimal TOML/XML; fresh-checkout guide and demo workflows are recorded in S-507603d3. CI passed book and Rust checks, the supported profile is linked, and T-18328cfa records licenses, Git-tag distribution and owner-controlled visibility.
