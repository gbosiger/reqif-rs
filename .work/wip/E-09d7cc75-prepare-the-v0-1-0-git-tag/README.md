---
{
  "id": "E-09d7cc75",
  "kind": "epic",
  "title": "Prepare the v0.1.0 Git tag",
  "status": "wip",
  "parent": null,
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "release/0.1.0",
  "base_branch": "master"
}
---
# Prepare the v0.1.0 Git tag

A downstream user should be able to pin the first public repository version to
one Git tag and reproduce its verified behavior.

## Scope and delivery

Combine the reviewed baseline, core, exchange and authoring changes in one
candidate. Distribute this version by Git tag. The owner will change repository
visibility and decides whether and how to license the project's own code.

## Acceptance criteria

- [ ] A clean checkout of the candidate passes the workspace checks on stable Rust and the supported minimum.
- [ ] The tag points to the verified commit with applicable third-party notices and the owner's project-license decision recorded.
