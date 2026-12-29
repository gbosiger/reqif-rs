---
{
  "id": "E-e76f51f2",
  "kind": "epic",
  "title": "Query project requirements from a local index",
  "status": "wip",
  "parent": null,
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": "feature/E-e76f51f2-query-project-requirements-from-a-local-index",
  "base_branch": "master"
}
---
# Query project requirements from a local index

A developer or coding agent needs quick answers about where a requirement is
defined, which code is linked as its implementation or test, and which records
may be affected by a change. The validated store and Lua API already expose
these links, but each CLI invocation reads and joins the source files again.

## Scope and delivery

Use SQLite as a rebuildable local index built from the validated `Store`. Project
files remain authoritative. Reuse Cargo root selection and validation, retaining
separate document scopes for independently joined roots. A small read-only CLI
with JSON output lets people and agents run common queries without learning SQL.
Start with lookup and one-hop traceability, add bounded typed-link traversal for
impact analysis, then teach agents to follow the same links and cite evidence.

Each project can build its own snapshot. A shared cross-repository catalog,
incremental refresh, database editing, and full-text or vector search are outside
the first version.

See the [existing query API](../../../book/src/reference/querying.md),
[source provenance](../../../book/src/reference/provenance.md), and
[coverage demo](../../../book/src/examples/coverage-demo.md).

## Acceptance criteria

- [ ] After indexing `reqif-coverage-demo` once, an agent can use the documented
  read-only queries to find `SWRS-DEMO-ADD`, cite its declaration and its
  `IMPL-FN-ADD` implementation link at distinct source locations, and follow a
  selected link type for impact analysis without reloading the project for each
  question. Missing evidence and incomplete traversal are visible in the answer.
