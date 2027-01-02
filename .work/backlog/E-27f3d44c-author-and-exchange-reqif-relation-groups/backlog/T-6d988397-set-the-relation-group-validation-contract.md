---
{
  "id": "T-6d988397",
  "kind": "task",
  "title": "Set the relation-group validation contract",
  "status": "backlog",
  "parent": "E-27f3d44c",
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Set the relation-group validation contract

Record a validation contract that the core, XML, and authoring implementers can use to make the same document pass or fail regardless of its source format.

## Scope

Compare [ReqIF 1.2 §10.8.33](https://www.omg.org/spec/ReqIF/1.2/PDF), the [OMG XML schema](https://www.omg.org/spec/ReqIF/20110401/reqif.xsd), and `crates/reqif-core/src/model/spec.rs`. The prose requires `LONG-NAME` for a group; the XSD and current model make it optional. Recommend requiring it in the validated model. The prose describes source and target roles, but its explicit membership constraint says each endpoint must appear in either named specification. Recommend enforcing that constraint in core and leaving stricter directional rules to project policy.

Specify the behavior for an empty group, a repeated reference to the same relation, an object used in both or multiple places within a specification, and unresolved or wrong-kind references. Use the existing group shape: it references existing relations, and the group instance has no `Values` slot even though a group type can declare attribute definitions.

## Acceptance criteria

- [ ] The relation-group section of `book/src/reference/supported-profile.md` records the agreed `LONG-NAME` and endpoint-membership rules as planned behavior, with the standards references and any deliberate interoperability differences.
- [ ] The same section gives expected outcomes for nested and shared objects, empty groups, duplicate members, and missing or wrong-kind references, so each adapter can reuse the same cases.
