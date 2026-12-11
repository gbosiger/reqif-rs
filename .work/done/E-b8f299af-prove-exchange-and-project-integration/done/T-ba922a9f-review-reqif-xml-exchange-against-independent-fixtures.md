---
{
  "id": "T-ba922a9f",
  "kind": "task",
  "title": "Review reqif-xml exchange against independent fixtures",
  "status": "done",
  "parent": "E-b8f299af",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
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
another family within the same role; T-d38fc680 tracks preserving concrete tag
expectations until join.

### Eclipse RMF cross-check

Used [Eclipse RMF at `b711d21a`](https://github.com/eclipse-rmf/org.eclipse.rmf/tree/b711d21a259d78b93ce76ccaa3a0d73ac446fcd6/org.eclipse.rmf.tests.reqif10.serialization/input)
as a source of independent inputs and the same revision's
`org.eclipse.rmf.reqif10.serialization/schema/` as a mirror of the schema.
Only `schemaLocation` URLs were made relative to the downloaded modules.
For each import, run `xmllint --nonet --noout --schema schema/reqif.xsd INPUT`,
`cargo req check --input INPUT`, then
`cargo req export --input INPUT --output OUTPUT` and validate `OUTPUT` the same way.

| Input | XSD and adapter result |
| --- | --- |
| `uc000/tc9xxx/TC0009000_valid_definedUnavailableSchemaLocation.reqif` | Original input and export validate; an unavailable schema-location hint does not prevent import. |
| Three `TC1300_*namespaceprefix.reqif` variants | Originals validate but contain unsupported relation-group instances. Delete only the `SPEC-RELATION-GROUPS` wrapper and subtree: the derived inputs and their exports all validate, and the exports are byte-identical across prefixes. All five references for the relation and hierarchy retain their original tag and target ID. |
| `TC1200_E0000_S10_Reference.reqif` | Original validates but includes `xhtml:dfn` outside this adapter's XHTML subset. Replace the contents of `reqif:THE-VALUE` with `<xhtml:p>Text <xhtml:em>emphasis</xhtml:em>.</xhtml:p>` and add a nested `ALTERNATIVE-ID` wrapper/record with `IDENTIFIER="fixture locator"` to the `SPEC-OBJECT`: both derived input and export validate, and both XHTML and alternative ID survive. |
| `SimpleReqIFWithUnknowToolExtensions.reqif` | Original validates; the documented tool-extension limitation rejects import. |
| `xhtml_with_defaultValues.reqif` from RMF's search tests | Contains `1.0.1` and other schema errors. An independent version-only mutation of a valid fixture confirmed both the XSD fixed-value rejection and the import rejection. The accepted fixtures export `1.0`. |
| Local `EDITABLE-ATTS` probe | Switching a reference to a string definition from `STRING-REF` to `REAL-REF` passes the XSD (`IDREF`); `v0.1.1` imports it and writes `STRING-REF`. Tracked in T-d38fc680. |

Exports from all four demo roots also validated with the schema mirror. These
checks cover the named documents. A separate writer preflight probe set
`[reqif.defaults]` to `title = "invalid \u0001 title"` on a compact document:
`check` passed, but export to stdout reported `invalid XML 1.0 character` and
produced zero bytes. The CLI test
`failed_validation_or_serialization_preserves_output` also covers preserving
an existing file under serialization failure.

## Acceptance criteria

- [x] The review lists matched and mismatched behavior with reproducible schema or fixture checks, and opens targeted fixes for supported-profile discrepancies.

The independent reviewer regenerated the supported exports and verified the
named matches and rejections. T-d38fc680 implements the typed-reference fix.


## Acceptance record

2026-12-10T15:51:50+00:00 — agent: Independent reviewer regenerated schema-valid RMF exports, verified typed references, hierarchy, XHTML, alternative IDs, and version, and reproduced the documented scope rejections and the v0.1.1 wrong-kind behavior.
