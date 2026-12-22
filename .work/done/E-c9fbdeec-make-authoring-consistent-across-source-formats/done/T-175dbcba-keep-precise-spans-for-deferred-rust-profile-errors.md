---
{
  "id": "T-175dbcba",
  "kind": "task",
  "title": "Keep precise spans for deferred Rust profile errors",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Keep precise spans for deferred Rust profile errors

A Rust author needs a registered profile error to point to the offending
token or target, even though selection happens after loading.

## Scope

T-0fbbd9ef found whole-attribute spans for a malformed target token, a missing
target in a multi-target annotation and duplicate targets. Preserve the parser
error span and each target span through compact resolution. Keep unrelated
unregistered candidates, including their syntax errors, ignored.

## Acceptance criteria

- [x] A syntax error from a selected Rust annotation or declaration profile
  points to the original token when available; the same unselected candidate
  still contributes no diagnostic.
- [x] Missing and duplicate annotation targets point to their own original
  string literals without changing generated links for valid targets.

The collector keeps the original parser error and falls back to the
attribute range when the parser cannot point to an original token. The
shared resolver retains the source range of each target in Rust and
Markdown, including on the generated relation's target reference.
Targeted tests passed across core, Rust and Markdown, along with scoped
formatting, Clippy and Rustdoc checks.

Independent review passed 120 tests and separate probes for exact generated
IDs, reference-role provenance, closing-delimiter diagnostics and whole-site
fallback. Unselected candidates remained silent.


## Acceptance record

2026-12-22T16:25:53+00:00 — agent: Independent review passed 120 tests and probes verifying exact Rust/Markdown target bytes, selected syntax and delimiter diagnostics, fallback, unselected silence, reference provenance and unchanged generated IDs. The recovered workspace suite also passed.
