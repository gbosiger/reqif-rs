---
{
  "id": "E-27f3d44c",
  "kind": "epic",
  "title": "Author and exchange ReqIF relation groups",
  "status": "backlog",
  "parent": null,
  "depends_on": [],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Author and exchange ReqIF relation groups

A team can already exchange individual trace links with `cargo req`, but a ReqIF document containing a `RelationGroup` is rejected. Teams need to exchange named bundles of links, such as the traces from a Customer Requirements specification to a System Requirements specification, without flattening the bundle or recreating it by hand.
They also need to look up which relations belong to a group and which groups contain a particular relation from the local SQLite index.

## Scope and delivery

Support relation groups as ordinary ReqIF data. A group is optional in a document; when present, it is validated automatically. The core model already has the group, its type, and its three references to member relations and source/target specifications. Reuse those associations and the existing post-join validation model.

The first useful increment is importing and exporting a validated group in ReqIF XML. Compact TOML and YAML and the existing legacy TOML spellings then let teams author the same group across project files. Groups are available through the existing generic Store queries and through two read-only SQLite membership lookups in S-40e797c6. References to specifications outside the joined document are outside this epic.

The validation contract in T-6d988397 resolves the differences between the ReqIF prose and XML schema before implementation.

## Acceptance criteria

- [ ] A split-source example authors and checks a group linking Customer Requirements to System Requirements, then exports and reimports it with the same identifier, type, source and target specifications, and member links.
- [ ] After indexing the example, `cargo req query` lists the relations in a group and the groups containing a relation, confined to the selected document scope.
- [ ] If a member link refers to an object outside both specifications, `cargo req check` reports the invalid group at the offending reference.
