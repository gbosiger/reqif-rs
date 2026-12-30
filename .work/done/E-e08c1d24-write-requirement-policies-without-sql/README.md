---
{
  "id": "E-e08c1d24",
  "kind": "epic",
  "title": "Write requirement policies without SQL",
  "status": "done",
  "parent": null,
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "feature/E-e08c1d24-write-requirement-policies-without-sql",
  "base_branch": "master"
}
---
# Write requirement policies without SQL

A requirements author wants CI to reject missing fields or verification links
without writing Lua or SQL. Today these policies require scripts even when a
rule is simply “every requirement needs at least one verification link.”

## Scope and delivery

Start with declarative TOML rules that select a SpecObject type and check
attribute presence or equality, or count related objects by direction, relation
type and eligible object types with optional minimum and maximum bounds. A rule
can specify a severity and message. Use the same typed object-and-relation query
model as the SQLite index in E-e76f51f2; keep SQL internal. Evaluate rules against
the current validated document so CI never passes using yesterday's published
snapshot.

Separate the policy API from its input syntax: TOML is the first configuration
format; custom Rust consumers can already check the validated `Store`. Project
attribute macros can reject local syntax such as malformed arguments or an
unsupported Rust item. Rules that need the resolved ReqIF model, such as the
target object type of an implementation link, run after join. That makes the
same policy apply to equivalent links from Rust, TOML, Markdown or XML.
`cargo req check` does not expand project macros.

Keep the first version to a few named checks. Use the
[Lua policy demo](../../../book/src/examples/lua-policy-demo.md) as a migration
example and keep existing Lua policies and reports working during the trial.
Use the [pinned S-Core policies](../../../book/src/examples/s-core-demo.md) as
a real-world check of what the first rules can express (T-4363953e).
Exercise the full pinned set through an opted-in project check in S-75d88cad.
Decide whether Lua can be deprecated only after identifying what declarative
rules cover and what still needs scripting.

Illustrative syntax for requiring exactly one test or inspection per
requirement, counted together:

```toml
[[rule]]
id = "requirement.verification"
object_type = "SOT-REQUIREMENT"
severity = "error"
message = "Link exactly one test or inspection."

[rule.require]
incoming = "SRT-VERIFIES"
related_types = ["SOT-TEST", "SOT-INSPECTION"]
min = 1
max = 1
```

## Acceptance criteria

- [x] An author can translate both checks from the Lua policy demo into a TOML
  rule file, run validation, and fix a missing verification link using the
  reported requirement and source location, without writing SQL or Lua.
- [x] A migration assessment records which existing Lua policies and reports
  the new rules can replace, and what must be kept or provided before any
  deprecation.

## Verification

The demo runs both checks through the [declarative policy format](../../../book/src/reference/policies.md)
on the joined document. Passing and failing cases match the Lua version,
including the original source location on failure. Failed validation blocks
replacing a previously published index. The S-Core project independently
opts into its full pinned policy set; its upstream parity probe matched all
32 violations on paired fixtures. The migration assessment in T-21c03a98
recommends keeping Lua validation and explicit reporting.

Both stable and Rust 1.91 passed 273 workspace tests and doctests. Strict
Clippy, Rustdoc and mdBook passed as well.


## Acceptance record

2026-12-30T14:04:41+00:00 — agent: The TOML conversion matches both shipped Lua validation checks; failures carry original locations and preserve old indexes. The S-Core adapter remains exact on the paired fixtures and scoped to its project. The accepted migration assessment retains Lua. Full stable/MSRV tests, Clippy, Rustdoc and mdBook passed.
