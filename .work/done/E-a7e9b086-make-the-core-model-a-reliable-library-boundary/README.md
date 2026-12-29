---
{
  "id": "E-a7e9b086",
  "kind": "epic",
  "title": "Make the core model a reliable library boundary",
  "status": "done",
  "parent": null,
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "feature/E-a7e9b086-make-the-core-model-a-reliable-library-boundary",
  "base_branch": "feature/E-435e4894-establish-a-public-project-baseline"
}
---
# Make the core model a reliable library boundary

A downstream Rust project needs to join source fragments and query a validated model through a small, explainable API.

## Scope and delivery

Audit current invariants and callers first. Keep one schema authority, deterministic joins, source diagnostics and validated read-only queries as a baseline for comparison. Treat `book/src/internals/incremental.md` as a proposal. Measure before choosing a storage change.

## Acceptance criteria

- [x] An external crate can use the documented interface to join, query and diagnose a representative document.
- [x] Any proposed change to the model or source boundary states its benefit and compatibility costs against the existing implementation.

## Verification

S-1f943774 verified the documented two-resource consumer on Rust 1.91.
It resolved a typed relation through the public API, and a missing target
produced the exact original path and byte range without a partial store.
The clean authenticated consumer was also verified at `v0.1.3`.

T-9311c65a measured both loading and joining and retained the heap join as
the validation boundary. Source-line indexing reduced the measured warm
whole-process check from 1,910 ms to 611 ms without changing diagnostics
or generated identity. Persistent parser archives were deferred.
T-cefd5e48 records the compatibility cost of changing generated identities:
portable identities would be opt-in rather than renaming existing IDs.


## Acceptance record

2026-12-29T12:18:58+00:00 — agent: Independent Rust 1.91 clean consumer at v0.1.3 resolved a typed link; the missing-target variant returned no Store and highlighted exactly design.toml:161..174. T-9311c65a measured the retained heap join and T-cefd5e48 records generated identity compatibility.
