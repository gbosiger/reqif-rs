---
{
  "id": "T-ba2ebb88",
  "kind": "task",
  "title": "Teach coding agents to query ReqIF and open source",
  "status": "done",
  "parent": "E-e76f51f2",
  "depends_on": [
    "S-0c7930f5",
    "S-1940fcdf"
  ],
  "implementer": "agent",
  "reviewer": "agent",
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

- [x] A reviewer following only the skill and the coverage demo can identify
  `SWRS-DEMO-ADD`'s declaration, open `Adder::add` through `IMPL-FN-ADD`,
  distinguish the test link, and run a bounded impact query.
- [x] With no implementation link or no local source location, the skill
  leads the reviewer to an explicit unknown instead of inferring a file or
  declaring the requirement satisfied.

## Verification

Followed the [skill](../../../../.agents/skills/reqif-query/SKILL.md) with a
fresh coverage index. It returned the requirement at Rust line 15,
`IMPL-FN-ADD` at the `Adder::add` annotation on line 29, and the separate
test on line 36. The bounded incoming implementation path returned one
affected object. Following the implementation filter on `SWRS-DEMO-RETURN`
returned an empty array, and an unknown ID failed distinctly. The skill
requires an explicit unknown for missing local locations and says not to
translate a Rust lexical locator into a file path.


## Acceptance record

2026-12-30T13:51:50+00:00 — agent: Followed the skill from a fresh coverage snapshot: declaration at line 15, Adder::add implementation at 29, test at 36, and bounded impact path. Empty implementation evidence and unknown IDs are distinct; the skill explicitly reports an unknown when source cannot be opened.
