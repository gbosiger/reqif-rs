---
{
  "id": "T-f871f808",
  "kind": "task",
  "title": "Preserve Markdown fences across CR line endings",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Preserve Markdown fences across CR line endings

A Markdown author should get the same declarations, diagnostics and line
numbers from LF, CRLF and bare-CR document line endings.

## Scope

Independent review of T-a0d55cad found a recognized bare-CR fence silently
omitted and a mixed CRLF/bare-CR fence reported as unclosed. Make fence
extraction recognize all three line endings with original byte offsets.
Use the same line-ending rules in the shared locator index so both
Markdown and YAML source hints count bare CR as a line break.

## Acceptance criteria

- [x] Valid recognized fences with bare CR or mixed line endings produce
  the expected declarations and one-based source locators, and malformed
  values still point at their exact original byte spans.
- [x] Existing LF and CRLF, closer, indentation and ordinary code block
  behavior is preserved.

The Markdown parser sees byte-length-preserving normalization of bare CR
only. Fence extraction passes the original source slice to the YAML loader.
The shared line index counts LF, CRLF and bare CR as single line breaks.
Regressions cover ordinary and nested blocks, locators and exact Unicode
diagnostic ranges. The stable workspace suite and Rust 1.91 targeted
suites passed.

Independent review verified all supported line endings, Unicode
coordinates, diagnostics at EOF, and ordinary and nested fence handling.
The 112 targeted tests, mixed-format CLI test and independent probes passed.


## Acceptance record

2026-12-22T16:41:33+00:00 — agent: Independent follow-up confirmed LF/CRLF/bare CR/mixed line endings, Unicode column and EOF byte accuracy, ordinary and nested Markdown fence boundaries; 112 targeted tests and mixed-format CLI test passed.
