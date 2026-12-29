---
{
  "id": "S-507603d3",
  "kind": "story",
  "title": "Follow the public guide from a fresh checkout",
  "status": "done",
  "parent": "E-435e4894",
  "depends_on": [
    "T-bebd26cd"
  ],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Follow the public guide from a fresh checkout

A new adopter wants to validate and export requirements before integrating the tool into their project.

## Behavior

Follow `README.md` and `book/src/getting-started.md` on a fresh checkout, then use an explicit input from outside the workspace. Compare documented limits and counts against observed behavior; fix misleading instructions rather than changing behavior to match prose by default.

## Acceptance criteria

- [x] The documented commands build the guide and produce a successful check and readable export without previous local setup.
- [x] The guide explains the difference between supported validation and full ReqIF conformance where a new user would encounter it.

## Verification

Built the guide from an archived checkout with this branch's book configuration
and onboarding changes. Installed `cargo-req` to a fresh prefix with
`cargo install --locked --offline --path crates/cargo-req --root PREFIX`.
Outside any Cargo project, the installed CLI checked the minimal TOML example,
exported it, and checked the XML (one resource, one object, 16 nodes in each
check). The coverage example checked successfully and the generic example
exported and reimported with seven objects and 41 nodes. The independent
reviewer also exercised both demo workflows and checked the rendered scope
note and the unchanged legacy fixture.


## Acceptance record

2026-12-08T20:36:47+00:00 — agent: Independent agent replayed the updated out-of-workspace guide with the normal CLI, checked both demo round trips, and verified the rendered supported-profile link and original legacy fixture. The implementer separately installed the locked CLI into a fresh prefix from an archived checkout and verified the updated commands.
