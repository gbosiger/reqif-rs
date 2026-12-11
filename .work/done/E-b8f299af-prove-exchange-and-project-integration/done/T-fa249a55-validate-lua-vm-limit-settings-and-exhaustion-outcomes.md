---
{
  "id": "T-fa249a55",
  "kind": "task",
  "title": "Validate Lua VM limit settings and exhaustion outcomes",
  "status": "done",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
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

## Verification

Before the fix, a Rust 1.91 consumer loaded an ordinary compact document and
received a successful warning from a policy configured with a memory limit
above `isize::MAX`. The same public-API probe checks both valid maximum settings
with a short report and invalid zero or out-of-range settings.
That probe now passes. A bounded `LuaPolicy::run` regression also reproduced
a successful partial warning after the old hook error was handled; the fixed
run returns a named `PolicyError` without diagnostics. A unit test verifies
the first sample past `u32::MAX` without needing to execute that many Lua
instructions. All 16 Lua tests passed on stable and Rust 1.91.

## Acceptance criteria

- [x] Upper-bound instruction settings still trigger the sampled check without
  overflow; out-of-range memory settings fail before script execution.
- [x] A completed run that crossed the sampled instruction budget returns a
  limit error rather than diagnostics, with documented sampling semantics.

Independent review passed all 16 Lua tests and verified the widened first
sample beyond `u32::MAX`. Removing only the final check in a scratch build
made the end-to-end regression return the partial warning again. Ordinary
Lua errors were unchanged without sampled exhaustion. Locked workspace tests
on stable and Rust 1.91, strict Clippy, formatting, Rustdoc and mdBook all
passed. The four demo exports were byte-identical across the change.


## Acceptance record

2026-12-10T22:39:20+00:00 — agent: Independent review passed all 16 Lua tests, verified the arithmetic boundary, and removed the final guard in scratch to confirm that the end-to-end regression then returned partial diagnostics. Stable and Rust 1.91 workspace checks passed.
