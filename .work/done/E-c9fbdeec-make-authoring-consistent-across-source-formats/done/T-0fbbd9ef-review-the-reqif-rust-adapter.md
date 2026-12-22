---
{
  "id": "T-0fbbd9ef",
  "kind": "task",
  "title": "Review the reqif-rust adapter",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Review the reqif-rust adapter

Review the Rust author's lexical contract and the parser integration used to enforce it.

## Scope

Trace `lib.rs` and `compact.rs` through Rustdoc, project attributes, deferred profile errors and lexical locators. Check supported item sites against the docs and tests. Assess dependency overlap and native token mapping only where it affects support or maintenance.

Preliminary repro: an explicit cooked `#[doc = "```reqif-spec\nid = \"REQ\"\ntype = \"MISSING\"\n```"]`
is accepted as a declaration but its missing-type diagnostic points to the
wrong bytes. The collector searches for decoded text in an escaped source
literal and falls back to the attribute start. Decide which explicit `doc`
attribute forms are part of the supported boundary and retain correct mapping
for any accepted forms.

## Verification

The preliminary failure for *parsed* values was fixed by T-5c992fc9 and
shipped in `v0.1.1`. Before this review's fix, malformed TOML still reported
the first item attribute: a cooked fence containing `values = @` emitted
`0..19` (`#[allow(dead_code)]`) instead of `74..75` (`@`). T-2d5571b5
tracks malformed TOML, opener and shape diagnostics.

On `v0.1.2`, an external Rust input put a raw `#[doc]` and a block doc
comment in `mod lexical`. Exported objects used `reqif-rust:lexical::Raw`
and `reqif-rust:lexical::Block`. `concat!` and a missing-file `include_str!`
inside `#[doc]` expressions produced no declarations and were not evaluated.
Replacing the type in both accepted fences with `MISSING` produced two
join diagnostics spanning exactly the original `"MISSING"` bytes. The
existing cooked-string tests cover escaped openers, UTF-8 and continuations.

The lexical audit confirmed ordinary items and impl methods, including local
items and outer attributes on extern blocks and macro invocations. Inner
module/method attributes attach to that item; crate-level ones are ignored.
Fields, variants, parameters, expressions, trait methods, foreign items,
associated const/type attributes, macro bodies and `cfg_attr` contents were
omitted. Direct markers in a disabled `cfg` branch still participated.
`#[::company::declare(...)]` matched the configured qualified path;
`other::declare` and its argument errors were ignored. Registered invalid
arguments failed only at join.

The audit observed `reqif-rust:outer::S::hit` surviving relocation and
unrelated line edits. Unnamed items inherit context and trait impls can
share a lexical locator; these are navigation hints, not disambiguators.
Two otherwise identical annotations on same-name trait methods can collide;
that error remains preferable to silently changing the existing IDs.

Scoped follow-ups:

- T-c122b558: raw Rust identifiers, combining-mark identifiers and ineffective
  registrations for reserved bare paths.
- T-175dbcba: deferred error and per-target source locations.
- T-9297b615: multiline inline TOML in Rustdoc and duplicate `toml_edit` versions.

`proc-macro2` supplies byte-span support and `quote` renders lexical impl
self-types. No dependency change was needed to complete this review.

## Acceptance criteria

- [x] The review gives verified examples of attachment, ignored sites and original diagnostics, and files bounded follow-ups for concrete defects.

Independent review reproduced supported and ignored sites, stable locators
after moving source, exact raw and block diagnostic spans, and deferred
selection. It also reproduced the three follow-up gaps.


## Acceptance record

2026-12-11T08:49:29+00:00 — agent: Independent audit verified supported and ignored lexical sites, registered profile deferral, original join spans and stable locators after moving the source. Three reproducible remaining gaps have scoped tickets.
