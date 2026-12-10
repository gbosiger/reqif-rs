---
{
  "id": "E-b8f299af",
  "kind": "epic",
  "title": "Prove exchange and project integration",
  "status": "wip",
  "parent": null,
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "feature/E-b8f299af-prove-exchange-and-project-integration",
  "base_branch": "feature/E-a7e9b086-make-the-core-model-a-reliable-library-boundary"
}
---
# Prove exchange and project integration

A team sharing requirement fragments between packages and tools needs predictable discovery, policy feedback and interchange.

## Scope and delivery

Review XML, Lua policy, and CLI as separate boundaries, then exercise the assembled workflow. Use external XML evidence where available and include deliberate failure cases. Keep claims limited to the supported ReqIF profile.

## Acceptance criteria

- [ ] An independent Cargo workspace can assemble explicit fragments, apply policy and exchange a validated document while preserving selected typed relationships.
- [ ] Review evidence distinguishes behavior proved by internal round trips from behavior checked against independent sources.
