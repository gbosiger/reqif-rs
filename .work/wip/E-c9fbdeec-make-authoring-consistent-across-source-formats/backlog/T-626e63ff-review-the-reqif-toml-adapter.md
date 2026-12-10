---
{
  "id": "T-626e63ff",
  "kind": "task",
  "title": "Review the reqif-toml adapter",
  "status": "backlog",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Review the reqif-toml adapter

Review compact and structural TOML behavior before changing either input path.

## Scope

Trace `load`, `emit` and `emit_at` through `lib.rs` and `bindings.rs`. Compare compact/legacy routing, unknown field rejection, span offsets and model-driven bindings. Preserve the first TOML block in `AGENTS.md` and distinguish syntax emission from successful validation.

## Acceptance criteria

- [ ] The review identifies supported entry points, verified behavior, and any reproducible binding or position defects as follow-up tickets.
