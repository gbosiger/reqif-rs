---
{
  "id": "T-ee01b3cc",
  "kind": "task",
  "title": "Normalize XML model identifier whitespace",
  "status": "backlog",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Normalize XML model identifier whitespace

An XML producer using schema-valid whitespace around an ID should still be able to exchange references to that ID.

## Scope

A fixture with `IDENTIFIER="  OBJ-TYPE  "` and a matching type reference passed the OMG XSD. `reqif-xml/src/lib.rs` preserved whitespace on the declaration but trimmed the reference, so join rejected both. Apply XML Schema ID/IDREF whitespace semantics at import, with raw diagnostic spans and no change to alternate IDs or ordinary string values.

## Acceptance criteria

- [ ] Padded XML IDs and references resolve to the canonical model identifier and can be re-exported.
- [ ] Invalid IDs still report original input locations, and whitespace in non-ID strings round-trips.
