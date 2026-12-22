---
{
  "id": "T-a0d55cad",
  "kind": "task",
  "title": "Review the reqif-md adapter",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Review the reqif-md adapter

Review which Markdown fences can author requirements and how their diagnostics map back to the original document.

## Scope

Compare `reqif-md/src/lib.rs`, its fence tests and the Markdown guide. Exercise closed, unclosed, nested and ordinary code fences, named profiles, and a multiline body with Unicode before a diagnostic.

## Acceptance criteria

- [x] The review records which fences qualify and whether source mapping survives extraction; confirmed discrepancies have scoped follow-ups.

## Verification

All seven fence forms loaded, including qualified names for both project
profile forms. Recognized openers in lists, blockquotes, and indented
fenced blocks failed; ordinary code samples and indented code blocks were
omitted. Both marker characters worked with longer closers, up to three
spaces of indentation, trailing ASCII spaces, CRLF, and at EOF. Missing
closers, other marker characters, short runs, four spaces of indentation,
and text, tabs, or Unicode space after a marker failed.

The matching name comes from the decoded Markdown info string. Entity escapes
and backslash escapes can therefore spell recognized names. Named fences must
pass basic body validation before requiring a registered profile. Both rules
are recorded in the Markdown guide.

A CRLF document with UTF-8 before the fence reported `92..101` for the
original `'mauvais'` value. After a multiline YAML scalar, an invalid `@`
reported `109..109` at the original position. Missing and duplicate annotation
targets retained their spans in the loader but previously lost them at join;
T-175dbcba tracks the shared fix. T-c122b558 also covers the shared named
profile path spelling.

All eight existing Markdown integration tests and both targeted CLI tests
passed during the audit.

Independent review reproduced the fence rules and UTF-8 diagnostic spans.
It also found a bare-CR fence silently omitted and mixed CRLF/bare-CR
fences reported as unterminated. T-f871f808 tracks both with original
byte offsets and locator line numbers.


## Acceptance record

2026-12-22T16:32:11+00:00 — agent: Independent review confirmed top-level and closer rules, decoded info strings and UTF-8 source mapping; discovered bare-CR omission is tracked in T-f871f808.
