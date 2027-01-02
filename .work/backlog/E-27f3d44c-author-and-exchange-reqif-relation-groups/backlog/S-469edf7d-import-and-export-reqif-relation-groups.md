---
{
  "id": "S-469edf7d",
  "kind": "story",
  "title": "Import and export ReqIF relation groups",
  "status": "backlog",
  "parent": "E-27f3d44c",
  "depends_on": [
    "T-3212cfb1"
  ],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Import and export ReqIF relation groups

A team importing another tool's ReqIF export needs to preserve named groups of trace links when exchanging the document again.

## Behavior

Bind `SPEC-RELATION-GROUPS` and `RELATION-GROUP` in `reqif-xml`. Follow the OMG XSD for wrapper ordering and reference spellings: `SOURCE-SPECIFICATION` and `TARGET-SPECIFICATION` use `SPECIFICATION-REF`, `SPEC-RELATIONS` uses `SPEC-RELATION-REF`, and `TYPE` uses `RELATION-GROUP-TYPE-REF`. Use the adapter's existing typed references, output preflight, and join path.

## Acceptance criteria

- [ ] Importing, exporting, and reimporting a group preserves its identifier, metadata, optional alternative ID, type, source and target specifications, and member references.
- [ ] A group with a wrong XML reference tag or a reference that fails core validation is rejected with a source-located diagnostic.

Verification: include an OMG-schema-compatible fixture with more than one group member and an empty-group case if permitted by T-6d988397. Check fixture structure against the XSD where practical; runtime XSD validation is outside this story.
