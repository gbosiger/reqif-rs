# Markdown

Markdown resources extract YAML-backed declarations from recognized fenced code
blocks. Openers must be top-level and start at the beginning of a line.
LF, CRLF and bare CR line endings are supported, and the file may begin
with one UTF-8 byte order mark (BOM). The explicit closer
must use the same marker (backticks or tildes) at least as many times as the
opener, with up to three leading spaces and only ASCII spaces after the marker.
Fence names are matched against the Markdown parser's decoded info string;
Markdown escapes and character references are decoded before matching.
ReqIF content is not inferred from headings, links, prose, or other code blocks,
and Markdown is not rendered as rich ReqIF content.

A `{reqif-yaml}` fence contains a complete compact YAML document with its `reqif`
root:

````markdown
```{reqif-yaml}
reqif:
  datatype:
    - id: DT-TEXT
      kind: string
  spec-object-type:
    - id: SOT-REQ
```
````

Direct declaration fences contain one YAML mapping:

````markdown
```{reqif-spec}
id: REQ-001
type: SOT-REQ
values:
  text: Authored in Markdown
```

```{reqif-relation}
id: REL-001
type: SRT-TRACE
source: REQ-001
target: REQ-002
```

```{reqif-specification}
id: SPEC
children: [REQ-001, REQ-002]
```

```{reqif-hierarchy}
id: H-EXTRA
parent: SPEC
object: REQ-002
```
````

The exact recognized direct fence names are `{reqif-spec}`, `{reqif-relation}`,
`{reqif-specification}`, and `{reqif-hierarchy}`.

Named profile fences use a macro name or path registered by a profile in compact
TOML or YAML. A custom declaration mapping requires `id`; its remaining fields are
resolved through that declaration profile:

````markdown
```{reqif-declaration:architecture}
id: REQ-ARCH-001
long_name: Authentication architecture
text: The architecture separates identity verification.
```
````

An annotation mapping accepts exactly `item` and `target`, and requires both.
`item` is a string naming the evidence item; `target` is passed to the annotation
profile registered under the fence suffix:

````markdown
```{reqif-annotation:implements}
item: authentication design
target: REQ-001
```
````

Markdown fence bodies use the same strict YAML value subset as
[Compact YAML](compact-yaml.md) and may not start with a BOM.
A recognized named fence must contain a valid mapping with its required
fields even when no profile is registered for its name; profile-specific
validation happens at join. Unrecognized fences are ignored. A Markdown file
without recognized ReqIF declarations is parsed but omitted from the joined
resource count.
