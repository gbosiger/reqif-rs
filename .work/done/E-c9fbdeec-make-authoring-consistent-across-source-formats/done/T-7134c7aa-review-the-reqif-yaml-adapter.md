---
{
  "id": "T-7134c7aa",
  "kind": "task",
  "title": "Review the reqif-yaml adapter",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Review the reqif-yaml adapter

Review whether the YAML frontend enforces the restricted authoring language consistently.

## Scope

Trace parser events, scalar classification and original spans in `reqif-yaml/src/lib.rs`. Compare what the guide promises about ambiguous scalars, duplicate keys and unsupported YAML forms. Cover standalone and embedded input with UTF-8 positions.

## Acceptance criteria

- [x] The review records supported/rejected cases with original positions and files tickets for confirmed discrepancies.

## Verification

The loader rejected anchors, aliases, tags, merge keys, decoded duplicate
keys, non-string keys, nulls and ordinary multiple documents. Canonical
integers used `i64`; decimal/exponent reals used finite `f64`. Quoted and
block scalars remained strings. `yes`, `on` and an RFC3339 timestamp stayed
strings. Numeric-looking plain scalars can be rejected conservatively; the
guide records the behavior and avoids promising lossless numeric conversion.

The standalone UTF-8 probe reported `154..161` for an unresolved `MISSING`
entry after accented text and emoji, and its embedded equivalent reported
`187..194`. CRLF worked; bare CR retains byte offsets but is not a line
break for the shared LF-based locator. A decoded duplicate key currently
points at the second entry's value.

Three concrete exceptions to the documented behavior were reproduced:
directives after a bare-CR comment or `...` marker loaded and joined;
a raw NUL silently hid a second document; and a leading BOM made the
parser treat `reqif` or `id` as a different key. T-17f107a6 covers the first
two. T-502fac1c records the BOM decision and also covers a BOM before the
first Markdown opener. All 15 focused YAML and Markdown tests passed
during the audit. Independent review reproduced the bypasses, truncation,
BOM and multibyte-span cases. T-f871f808 tracks bare-CR source locators.


## Acceptance record

2026-12-22T16:32:11+00:00 — agent: Independent review reproduced gaps around directives, truncation and BOM handling plus exact UTF-8 diagnostic bytes. The affected fixes and bare CR locator work have bounded tickets.
