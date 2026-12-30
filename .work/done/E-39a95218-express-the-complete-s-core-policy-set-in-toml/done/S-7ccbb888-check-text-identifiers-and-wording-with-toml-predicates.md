---
{
  "id": "S-7ccbb888",
  "kind": "story",
  "title": "Check text identifiers and wording with TOML predicates",
  "status": "done",
  "parent": "E-39a95218",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Check text identifiers and wording with TOML predicates

A policy author wants to restrict an authored field, check the shape of an
object ID, or flag weak wording without writing a script.

## Behavior

Add generic predicates over explicit string values, string-representable
native values where selected by a rule, and model identifiers. Support
required and optional pattern checks, a delimiter-based identifier part
count, and configurable forbidden-word matching. Allow one rule to select
several exact object types where useful. Define match mode, newline, token,
case, and missing-value behavior explicitly. Where S-Core treats a blank
string or integer zero as missing, express that in its generated rules
instead of changing existing native presence semantics.

## Acceptance criteria

- [x] The policy reference and tests demonstrate a required versus optional
  text pattern, an ID that passes a regex but fails the part count, and a
  forbidden word that is reported only for selected types.
- [x] Pinned pattern forms can be expressed without invoking Python at runtime.
  The tests cover the matching boundaries in T-4363953e, including a final LF,
  numeric text where applicable, and Unicode whitespace in wording.
- [x] Unknown fields, invalid patterns, and incompatible operand types fail
  configuration. Existing field and link-count rules still work unchanged.

## Verification

The generic TOML rule test covers exact multi-type selectors, terminal-newline
pattern matches, explicit integer conversion and opt-in empty/zero handling,
part counts independent of regex, Unicode whitespace and repeated weak words,
and invalid patterns or definition IDs. The policy tests passed on Rust 1.91.
Strict Clippy passed for `reqif-policy` and `cargo-req`. The conversion and
comparison for every pinned S-Core pattern are covered in S-8de35c36.


## Acceptance record

2026-12-30T15:51:29+00:00 — agent: Reviewed the generic text rule tests on Rust 1.91: required/optional patterns, a valid regex with invalid part count, multi-type selection, wording token boundaries, explicit empty and zero modes, and rejection of invalid input. Native policy regression and strict Clippy passed.
