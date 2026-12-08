---
{
  "id": "T-26078d69",
  "kind": "task",
  "title": "Reject duplicate content within one root event session",
  "status": "done",
  "parent": "E-435e4894",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Reject duplicate content within one root event session

The public event builder must reject duplicate singleton containment within a root session without breaking document assembly across fragments.

## Scope

`ResourceBuilder` currently accepts `Root → Content → End → Content → End → End` and silently merges both `Content` events into the canonical shell. Check occurrence per root session and reuse the existing singleton diagnostic and poison behavior. Preserve header-only fragments and valid merging across sessions.

## Acceptance criteria

- [x] A second `Content` in the same root session returns a duplicate-containment error pointing to both locations, and `finish` returns no resource.
- [x] Separate valid sessions and resources still merge their content, with no change to valid fragment output.

## Verification

The new test failed on the original builder at the second `Content` event.
With the change, all 24 focused store tests passed, including repeated-root
sessions, cross-resource merging and header-only fragments. An independent
reviewer exercised the tests and confirmed the formatting check.


## Acceptance record

2026-12-08T20:46:18+00:00 — agent: Independent reviewer confirmed model-driven singleton check, original locations, poisoned builder and valid root-session merging. All 24 focused store tests passed; the formatting correction was independently rechecked.
