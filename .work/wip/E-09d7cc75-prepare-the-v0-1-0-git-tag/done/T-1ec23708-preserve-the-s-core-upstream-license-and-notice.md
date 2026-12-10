---
{
  "id": "T-1ec23708",
  "kind": "task",
  "title": "Preserve the S-Core upstream license and notice",
  "status": "done",
  "parent": "E-09d7cc75",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Preserve the S-Core upstream license and notice

Ship the upstream Apache-2.0 license and attribution with the vendored Eclipse
S-Core metamodel and its generated example artifacts.

## Scope

Use the pinned revision in `examples/s-core-demo/upstream/README.md` and copy
its LICENSE and NOTICE beside the vendored file. Document which files are
generated from the metamodel. This ticket does not select a root license.

## Acceptance criteria

- [x] The license and notice match the files at the pinned upstream revision.
- [x] The example points readers to the attribution and identifies the generated material.

The independent reviewer fetched both files again and checked them
byte-for-byte against the candidate. The metamodel's documented checksum
still matches. The attribution README identifies all three derived files.


## Acceptance record

2026-12-09T21:46:14+00:00 — agent: Independent reviewer fetched LICENSE and NOTICE from the exact pinned revision, compared them byte-for-byte, checked the metamodel checksum and verified that the attribution covers all three generated files.
