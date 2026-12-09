---
{
  "id": "T-24f8ed14",
  "kind": "task",
  "title": "Review the reqif-lua policy boundary",
  "status": "backlog",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Review the reqif-lua policy boundary

Review `reqif-lua` as a read-only extension API and identify what library and CLI callers may rely on.

## Scope

Compare the Lua API guide with engine construction and policy tests. Review snapshot conversion, diagnostic provenance, script isolation, resource limits including host-side work, and error semantics.

Preliminary independent checks: returned snapshots are detached and runs start
with fresh globals. A sparse `report.related` sequence can silently drop entries
after a hole, and numeric `rule` and `message` values coerce to strings; decide
what API v1 promises for both. VM limits do not account for Rust-side snapshot
construction or diagnostic storage. T-8afbc023 covers the confirmed discrepancy
between diagnostic locations and the canonical identifier namespace.

## Acceptance criteria

- [ ] The review names supported policy behavior and verified limits with evidence, and separates unsupported promises from actionable defects.
