---
{
  "id": "T-24f8ed14",
  "kind": "task",
  "title": "Review the reqif-lua policy boundary",
  "status": "done",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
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

## Verification

`cargo test --locked -p reqif-lua` exercises all seven value families,
identifier-based relation traversal, canonical subject/related provenance
(including alternative-ID collisions), invalid reports, library restrictions
and ordinary instruction-limit and allocator-limit failures. `find` and
`value` return `nil` for missing identifiers; relation traversal and
diagnostic locations reject unknown identifiers.

An explicit CLI script changed `reqif.find("REQ").long_name` and inserted a
local value; later queries returned the original data. In an external workspace
with two selected roots, one `lua SCRIPT` invocation ran the same script twice.
A global set in the first root was unset in the second, and the script printed
each root's distinct object title. Failing metadata policies were skipped by
`lua`, while `check` ran them with `print` unavailable and suppressed its normal
output on failure. In a separate script, a warning followed by an unhandled
Lua error returned the execution error without the accumulated warning.

`T-36f285da` enforces explicit string types and dense related arrays in reports.
The query filter signatures and the canonical identifier namespace are unchanged.

### VM controls and host work

The default 64 MiB limit is set on the Lua allocator after VM initialization.
The instruction hook samples each 1,000 instructions and errors when its
counter exceeds the configured value (default 1,000,000). A finite workload
completed with a configured instruction limit of 1, while a longer finite
workload failed with 5,000. The cap excludes model indexing, Rust snapshot and
query work, accumulated diagnostics, script reads, and elapsed time. The
adapter does not impose separate diagnostic or host memory quotas.

T-fa249a55 tracks two unsupported extreme settings and a missing check of the
recorded hook outcome at return. The current controls must not be presented as
a comprehensive execution deadline or process resource limit.

The review also confirmed that `value` does not apply definition defaults.
On a successful run the library returns reported errors as data, while the
CLI finishes the scheduled policies and then rejects the result. Unhandled
Lua execution failures stop at that script; earlier scripts' output may
already be visible.

## Acceptance criteria

- [x] The review names supported policy behavior and verified limits with evidence, and separates unsupported promises from actionable defects.

Independent review repeated the two-root isolation and unhandled-error
checks, confirmed the reference guide, verified both extreme-setting findings
statically, and confirmed with a finite workload that a handled hook error
can currently leave a successful run. T-fa249a55 records those findings.


## Acceptance record

2026-12-10T22:33:25+00:00 — agent: Independent review verified fresh detached snapshots in a single two-root invocation, failure semantics, documented allocator/host boundaries and the scoped VM budget findings.
