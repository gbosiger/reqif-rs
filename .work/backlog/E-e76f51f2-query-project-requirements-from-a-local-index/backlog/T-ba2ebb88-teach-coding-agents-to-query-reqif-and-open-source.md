---
{
  "id": "T-ba2ebb88",
  "kind": "task",
  "title": "Teach coding agents to query ReqIF and open source",
  "status": "backlog",
  "parent": "E-e76f51f2",
  "depends_on": [
    "S-0c7930f5",
    "S-1940fcdf"
  ],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Teach coding agents to query ReqIF and open source

Ship a project-local agent skill for finding a requirement, following declared
implementation or test links, and inspecting affected requirements before
changing code.

## Scope

Use the documented CLI and JSON results from the lookup and impact stories.
The skill explains explicit index creation and refresh, selecting a document,
and locating project-defined relation types. It cites the requirement ID, the
typed link, and available original path and position. It checks the snapshot's
scope and build time and explains refresh when known edits are newer. An
implementation link is declared evidence; it does not prove satisfaction.

## Acceptance criteria

- [ ] A reviewer following only the skill and the coverage demo can identify
  `SWRS-DEMO-ADD`'s declaration, open `Adder::add` through `IMPL-FN-ADD`,
  distinguish the test link, and run a bounded impact query.
- [ ] With no implementation link or no local source location, the skill
  leads the reviewer to an explicit unknown instead of inferring a file or
  declaring the requirement satisfied.
