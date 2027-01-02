---
{
  "id": "T-2e69f5e2",
  "kind": "task",
  "title": "Validate opted-in tool extensions at join",
  "status": "backlog",
  "parent": "E-150dc058",
  "depends_on": [
    "T-36d2e580"
  ],
  "implementer": null,
  "reviewer": null,
  "branch": null,
  "base_branch": null
}
---
# Validate opted-in tool extensions at join

Provide a single core validation boundary for tool extensions so direct event callers and XML adapters must meet the same contract before a payload becomes part of a validated `Store`.

## Scope

Use T-36d2e580 to add a narrowly scoped `Reject`/`Preserve` option (names provisional). Keep `Store::join` strict and add an options-based entry point. Reuse `ToolExtension`, `Event::Payload`, `ForeignXml`, and the existing source spans. Check fragments and cumulative limits after assembling the resources, with an earlier check wherever needed to avoid copying an oversized payload. Keep foreign XML checks separate from XHTML normalization. Existing identifier resolution and ReqIF validation still apply.

## Acceptance criteria

- [ ] Default join continues to reject extensions; opted-in join retains valid fragments in document order without changing ordinary XHTML handling.
- [ ] Invalid fragments from direct builder events fail with source-located diagnostics, including invalid namespace or placement and limits exceeded individually or across resources.
