---
{
  "id": "T-36d2e580",
  "kind": "task",
  "title": "Define and prototype opaque XML preservation",
  "status": "backlog",
  "parent": "E-150dc058",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Define and prototype opaque XML preservation

Record the preservation contract and prove the namespace handling on a representative fixture before changing how the core store or XML adapter accepts these payloads.

## Scope

Start from [ReqIF 1.2 §9.2.4](https://www.omg.org/spec/ReqIF/1.2/PDF), the `##other` wildcard in the [OMG XML schema](https://www.omg.org/spec/ReqIF/20110401/reqif.xsd), and the existing `Event::Payload` and `ToolExtension` shapes. Prototype preserving an ordered XML fragment per extension node. Compare using source slices with restored namespace context against reserializing the subtree. Test an ancestor-bound prefix used in a qualified attribute value, nested rebinding, default namespaces, multiple child elements, an empty extension, and multiple extension blocks. Merely preserving element and attribute expanded names may lose namespace context used by vendor-defined values.

Specify the treatment of inherited XML context, significant text and whitespace, comments, CDATA, and processing instructions. Set concrete limits for payload size and nesting depth and a cumulative document budget; identify where each limit is checked before copying or materializing payload data. DTDs and external resource resolution stay disabled. Distinguish payload limits from any bound on overall XML parser memory.

## Acceptance criteria

- [ ] The tool-extension section of `book/src/reference/supported-profile.md` records the selected fragment representation, preservation guarantees, permitted XML shape, and limits as planned behavior.
- [ ] A fixture and prototype result demonstrate that the selected representation retains namespace meaning and order after a fragment is moved into an exported document.
