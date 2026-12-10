---
{
  "id": "T-ee01b3cc",
  "kind": "task",
  "title": "Normalize XML model identifier whitespace",
  "status": "done",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Normalize XML model identifier whitespace

An XML producer using schema-valid whitespace around an ID should still be able to exchange references to that ID.

## Scope

A fixture with `IDENTIFIER="  OBJ-TYPE  "` and a matching type reference passed the OMG XSD. `reqif-xml/src/lib.rs` preserved whitespace on the declaration but trimmed the reference, so join rejected both. Apply XML Schema ID/IDREF whitespace semantics at import, with raw diagnostic spans and no change to alternate IDs or ordinary string values.

## Acceptance criteria

- [x] Padded XML IDs and references resolve to the canonical model identifier and can be re-exported.
- [x] Invalid IDs still report original input locations, and whitespace in non-ID strings round-trips.

XML model identifiers and ID references share boundary trimming for space,
tab, CR and LF. Alternative IDs and ordinary strings preserve their parsed
whitespace. All 23 XML tests passed; independent review confirmed a padded
invalid reference reports its original raw span.


## Acceptance record

2026-12-09T11:00:21+00:00 — agent: Independent reviewer confirmed model-ID and IDREF XML whitespace, preservation of alternate IDs and strings, and source spans for invalid padded values. All 23 XML tests passed.
