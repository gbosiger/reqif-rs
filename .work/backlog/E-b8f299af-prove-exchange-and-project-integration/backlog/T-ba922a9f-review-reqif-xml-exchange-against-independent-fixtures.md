---
{
  "id": "T-ba922a9f",
  "kind": "task",
  "title": "Review reqif-xml exchange against independent fixtures",
  "status": "backlog",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Review reqif-xml exchange against independent fixtures

Establish interoperability evidence beyond the writer reading its own output.

## Scope

Review XML import, output preflight, namespaces and supported constructs against the OMG schema or independently sourced fixtures with clear provenance. Compare header version, typed references, hierarchy, XHTML and alternative IDs; document the limits of whichever checks are available.

Preliminary independent export evidence: all four example roots, plus the XHTML
and enumeration TOML fixtures in `crates/reqif-xml/tests/xml.rs`, validated with
`xmllint --nonet --noout --schema` against the normative
[ReqIF XSD](https://www.omg.org/spec/ReqIF/20110401/reqif.xsd). The OMG driver and
its W3C modules were downloaded and their `schemaLocation` references pointed
at local copies, with no other schema changes. This covers those outputs;
independent input fixtures and other supported or rejected shapes remain open.

An independent import fixture passed the XSD and mapped the version and
references correctly, including prefixed XML and noncanonical wrapper order.
T-083646e8 and T-ee01b3cc track valid inputs it exposed as rejected. An editable
attribute reference tag naming one concrete family can currently resolve to
another family within the same role; this is a semantic check beyond the XSD
and would require preserving concrete tag expectations until join.

## Acceptance criteria

- [ ] The review lists matched and mismatched behavior with reproducible schema or fixture checks, and opens targeted fixes for supported-profile discrepancies.
