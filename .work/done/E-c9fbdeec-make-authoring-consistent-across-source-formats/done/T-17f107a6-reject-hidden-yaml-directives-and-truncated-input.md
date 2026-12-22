---
{
  "id": "T-17f107a6",
  "kind": "task",
  "title": "Reject hidden YAML directives and truncated input",
  "status": "done",
  "parent": "E-c9fbdeec",
  "depends_on": [],
  "implementer": "agent",
  "reviewer": "agent",
  "branch": null,
  "base_branch": null
}
---
# Reject hidden YAML directives and truncated input

A YAML author needs the loader to enforce its documented restrictions and
diagnose input it cannot parse completely.

## Scope

T-7134c7aa reproduced accepted directives after a bare-CR comment and
after a leading `...` marker. It also found that Saphyr treats a raw NUL as
EOF and silently drops the remainder. Diagnose directives in a YAML
document prelude and reject raw characters forbidden by YAML 1.2 before
parsing. Keep quoted or block-scalar content distinct from directives and
raw characters distinct from escapes.

## Acceptance criteria

- [x] Directives after a bare-CR comment or leading `...` report the original
  `%` byte, in standalone YAML and in Markdown bodies.
- [x] A raw NUL before a suffix and other forbidden raw characters report
  the offending original bytes instead of dropping content or accepting it.

The prelude scan recognizes CR, LF and CRLF, including document-end
markers skipped by the parser. Quoted and block scalar text containing
`%` remains content. Before emitting parser events, the loader checks raw
characters during byte-index construction; quoted escapes retain their
decoded values. The standalone and embedded regressions passed on stable
Rust and Rust 1.91.

Independent review reproduced the original directive and NUL cases and
confirmed the fix with additional mixed-line-ending directives,
forbidden raw code points, valid escapes and exact byte spans.


## Acceptance record

2026-12-22T16:32:11+00:00 — agent: Independent review verified mixed EOL directives and skipped markers at the percent byte, raw forbidden code points at their original bytes, and decoded escape behavior in standalone and embedded inputs.
