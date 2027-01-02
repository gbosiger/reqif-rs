---
{
  "id": "E-150dc058",
  "kind": "epic",
  "title": "Preserve vendor tool-extension XML on request",
  "status": "backlog",
  "parent": null,
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Preserve vendor tool-extension XML on request

A team exchanging ReqIF with a vendor tool may receive `REQ-IF-TOOL-EXTENSION` blocks for views or other tool-specific metadata. Today `cargo req` rejects these documents. Users who opt in need to validate the standard ReqIF data and send the vendor XML back without losing it.

## Scope and delivery

Deliver opt-in XML import and export first. Keep strict rejection as the default. The proposed CLI option is `--tool-extensions preserve`, with matching library options; export without permission must fail if the store contains extensions. Reuse the existing `ToolExtension` node and `ForeignXml` payload slot.

Preserve ordered, namespace-correct XML content as opaque data. The tool does not interpret vendor fields, load external resources, rewrite references inside extensions, or promise byte-for-byte output. TOML/YAML payload authoring, vendor-aware editing, `.reqifz` attachments, and exposing vendor payload bodies in SQLite or Lua are outside this epic. T-36d2e580 sets the preservation contract and limits before implementation.

## Acceptance criteria

- [ ] With preservation enabled, a representative ReqIF document with multiple extension blocks passes `cargo req check`, exports, and reimports with the vendor content, ordering, and namespace bindings required by the agreed contract.
- [ ] By default, the same input is rejected with a diagnostic that names the opt-in; enabling it still rejects invalid core ReqIF or invalid extension XML, without replacing an existing destination file.
