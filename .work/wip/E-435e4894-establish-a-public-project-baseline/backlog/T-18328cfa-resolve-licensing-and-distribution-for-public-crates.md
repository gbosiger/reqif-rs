---
{
  "id": "T-18328cfa",
  "kind": "task",
  "title": "Resolve licensing and distribution for public crates",
  "status": "backlog",
  "parent": "E-435e4894",
  "depends_on": [
    "T-82487d68"
  ],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Resolve licensing and distribution for public crates

Record the maintainer's license and distribution decisions so downstream projects know whether and how they can use the crates.

## Scope

Use the audit in T-82487d68 as the inventory. The release channel and project license require owner approval. For distributions shipping the S-Core demo, account for the pinned upstream license, notice and generated material. For registry release, verify names, package metadata and sibling dependency versions before publishing.

## Acceptance criteria

- [ ] The chosen project license and third-party notices are present for the material actually distributed.
- [ ] The distribution method is documented and verified with a clean consumer or a dry run of the intended release process.
