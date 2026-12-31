# Declarative Policies

Configure per-document checks on the validated ReqIF model without Lua or SQL:

```toml
[package.metadata.req]
policies = [{ rules = "requirements/rules.toml" }]
```

Paths are relative to the owning manifest. `check`, `export`, and `index` run
all configured policies after join, in workspace, selected root, and explicit
include order. A policy error blocks validation and publication, even if a
previously published index is still valid for its old inputs. Warnings only
report violations. `--input` and the explicit `lua` command skip metadata
policies. [Lua scripts](lua.md) and declarative files can share the ordered
`policies` list.

A rule selects all `SpecObject`s of one exact `object_type` ID. Each rule has
a nonempty unique `id` within its file and one `require` table. Omitted
`severity` defaults to `"error"`; `"warning"` is also supported. Omit
`message` to report the reason for the failure, or set it to project-specific
instructions. Diagnostics cite the rule, subject ID, and original source span
when available. Unknown type, attribute and relation IDs are configuration
errors even when there are no objects of the selected type.

## Explicit values

```toml
[[rule]]
id = "record.status"
object_type = "SOT-REQUIREMENT"
require = { attribute = "AD-STATUS" }

[[rule]]
id = "requirement.valid-status"
object_type = "SOT-REQUIREMENT"
require = { attribute = "AD-STATUS", equals = "valid" }
```

`attribute` is a definition ID owned by the selected object type. With no
`equals` field, an explicit value passes regardless of its contents: `false`,
`0`, and `""` are present. An omitted value fails, even when the definition
has a default. In the equality example, an explicit `"valid"` passes;
`"draft"` and an omitted status fail.

Equality uses the definition's native value family. Use TOML booleans,
integers, and numbers for the corresponding scalar values; an integer may be
used for a real definition. Strings are compared as authored. Dates use
quoted RFC 3339 strings and compare by instant. XHTML strings compare after
the same normalization as authored XHTML. Enumeration operands are arrays
of distinct literal IDs from the definition's datatype, compared without
regard to order. Incompatible values are configuration errors.

## Text and identifiers

```toml
[[rule]]
id = "requirement.identifier-parts"
object_types = ["SOT-REQUIREMENT", "SOT-TEST"]
require.text = { field = "identifier", test = { parts = { separator = "__", count = 2 } } }

[[rule]]
id = "requirement.status-pattern"
object_type = "SOT-REQUIREMENT"
require.text = { field = { attribute = "AD-STATUS" }, test = { pattern = '\A(valid|draft)\z' } }
```

`object_types` selects a nonempty list of exact types instead of `object_type`.
With several types, `field = { attributes = ["AD-REQ-TITLE", "AD-TEST-TITLE"] }`
chooses the definition owned by each type. Text checks accept explicit strings
or decimal integers and can also read the object's `identifier`. `pattern`
uses Rust regex syntax and searches by default; `\A` and `\z` anchor the
entire input. `parts` counts even empty parts between non-overlapping separators;
use an additional pattern when empty parts are invalid.

For wording, use `test = { forbidden_words = ["must", "really"] }`. It reports
each forbidden token, ignoring case and trimming ASCII punctuation at the
edges of whitespace-delimited tokens. A hyphen inside a token is retained
(`must-have` does not match `must`). An omitted value normally fails a text
check. Set `optional = true` to skip it, or use `empty_as_missing` and
`zero_as_missing` to opt into treating those explicit values as missing for
that check only.

## Distinct related objects

```toml
[[rule]]
id = "requirement.verification"
object_type = "SOT-REQUIREMENT"
message = "Link exactly one test or inspection."

[rule.require]
incoming = "SRT-VERIFIES"
related_types = ["SOT-TEST", "SOT-INSPECTION"]
min = 1
max = 1
```

`incoming` selects relations whose target is the subject; `outgoing` selects
relations whose source is the subject. Specify exactly one direction with an
exact relation type ID. `related_types` lists exact object type IDs for the
other endpoint; an omitted or empty list accepts any type. Count each
eligible endpoint once, even when several relations lead to it. Supply at
least one inclusive bound, `min` or `max`.

Two links to the same test pass the example. One test and one inspection fail
because there are two distinct eligible objects. A link of another type, or
a link to an object of an ineligible type, does not contribute to the count.
Use `min = 1` alone for at least one, or separate rules to require one object
of each type. This rule does not require every endpoint to be eligible. On
failure, available locations of counted endpoints are included as related
evidence.

## Check every related object

```toml
[[rule]]
id = "critical.verifier-status"
object_type = "SOT-REQUIREMENT"
when.field = { value = { attribute = "AD-CRITICAL" }, test = { equals = true } }

[rule.require.every]
incoming = "SRT-VERIFIES"
predicate.field = { value = { attributes = ["AD-TEST-STATUS", "AD-REVIEW-STATUS"] }, test = { equals = "valid" }, report_missing = true }
```

`when` can qualify any rule by a predicate on the subject. `require.every`
checks each edge of the specified type and direction, using its other object
as the predicate's subject. An invalid endpoint reports its ID, relation ID,
and location. A mixture of valid and invalid endpoints fails. Zero links pass
this check; use a separate count rule for required links.

Value predicates use `equals`, `not_equals`, `contains` (literal substring),
or `matches` (Rust regex). `value = "identifier"` tests the actual ID,
including on an endpoint whose resolved type is different from what its ID
suggests. Missing explicit values make field predicates false, including
`not_equals`; set `report_missing = true` for a separate diagnostic.
`all`, `any`, `not`, and `constant` compose predicates for subjects or
endpoints. Every operand is evaluated, so a failed alternative does not hide
a configured missing-value diagnostic. `not` negates the predicate result,
including a false result due to an absent value.

The [policy demo](../examples/lua-policy-demo.md) contains a working
translation from Lua. Rust callers can construct `reqif_policy::Rule` values
or use `parse_toml`, then call `evaluate(&store, &rules)`. Evaluation does not
open a snapshot or read source files. The `tools/bench-source-store/README.md`
benchmark records explicit field and link-count evaluation separately from
loading and joining: the two checks took a median **15.34 ms** against the
19,000-object mixed-format fixture, excluding parsing, loading and join.

## When to use Lua

Use declarative rules for explicit values, typed link counts, and endpoint
predicates. Use a configured [Lua policy](lua.md) for checks that compare fields
on different objects or attach custom evidence. Use `cargo req lua
SCRIPT` for ad hoc reports. The [S-Core demo](../examples/s-core-demo.md)
shows the same generic rule forms applied to a complete pinned policy, with
Lua and Python available for comparison.
