# Source Provenance

Model-applicable TOML, YAML, and Markdown declarations receive a precise source
locator:

```text
reqif-source:<percent-encoded-path>#L<line>:C<column>
```

Lines and Unicode-character columns are one-based. LF, CRLF and bare CR
each count as one line break. Only URI-unreserved path bytes and `/` remain
literal. Rustdoc declarations and records generated from Rust attributes
instead receive a stable lexical item locator:

```text
reqif-rust:module::Type::item
```

This locator changes when the lexical item context changes or is renamed, but not
when unrelated lines are edited or the file moves. It is a navigation hint, not a
globally unique identity. It describes the syntax-tree namespace observed in one
file; the loader does not resolve modules, imports, aliases, or macros. Explicit
`alternative_id` values win the one model slot.

Alternative IDs are external identifiers. They are not globally indexed by
`Store::find`, need not be globally unique, and survive XML exchange. Root, content,
header, and attribute-value nodes receive no automatic locator.

Library callers control source locator paths through `LoadedSource`.
Metadata-discovered CLI paths are workspace-relative when possible; explicit inputs
are relative to the current directory when possible. Other paths remain unchanged,
so source locators are not guaranteed portable across checkouts.

Generated object, relation, and hierarchy IDs are bounded UUIDv5-based identifiers.
Changing source lines affects TOML, YAML, and Markdown locators but neither Rust
item locators nor generated identity. Trace identity still depends on profile,
source path/item evidence, and target.

## Annotation IDs across checkouts

The diagnostic source path is a hash input for generated annotation IDs and
appears as text in the optional evidence attribute. Exporting identical source
from two checkout locations can produce different generated object and relation
IDs. Explicit object IDs and names derived from `id_prefix` are unaffected by
the checkout location. The Rust item locator and a workspace-relative source
locator may stay the same even when the generated IDs differ.

Library callers building sources in memory can use consistent logical source
names to control this behavior. `with_locator_path` only changes navigation
locators; it does not change diagnostic paths, generated identity, or evidence.

Switching the hash input would rename existing `C_` and `R_` IDs. Any future
logical identity path would therefore be opt-in: the default would preserve
existing IDs, and choosing a different hash input would leave configured
evidence values unchanged.
