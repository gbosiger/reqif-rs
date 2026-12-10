---
{
  "id": "T-fa249a55",
  "kind": "task",
  "title": "Validate Lua VM limit settings and exhaustion outcomes",
  "status": "backlog",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Validate Lua VM limit settings and exhaustion outcomes

A library caller who configures a Lua VM budget needs the setting to remain
enforced at the upper end of its public type, and needs to know whether a run
exceeded the budget before trusting its diagnostics.

## Scope

T-24f8ed14 found that the saturating `u32` counter cannot exceed
`u32::MAX` and that the pinned `mlua` allocator represents its limit as a
signed size, so values above `isize::MAX` do not enforce a cap. A sampled hook
error is also an ordinary Lua error, with no check for recorded budget
exhaustion when execution returns. Reject unsupported configuration
explicitly and define the observable result of a run that exceeds its sampled
budget. Use finite test workloads and arithmetic boundary tests. A hard
deadline, native callback accounting, and Rust heap quotas are separate work.

## Acceptance criteria

- [ ] Upper-bound instruction settings still trigger the sampled check without
  overflow; out-of-range memory settings fail before script execution.
- [ ] A completed run that crossed the sampled instruction budget returns a
  limit error rather than diagnostics, with documented sampling semantics.
