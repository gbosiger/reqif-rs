# Source Provenance

Model-applicable TOML, YAML, and Markdown declarations receive a precise source
locator:

```text
reqif-source:<percent-encoded-path>#L<line>:C<column>
```

Lines and Unicode-character columns are one-based. Only URI-unreserved path bytes
and `/` remain literal. Rustdoc declarations and records generated from Rust
attributes instead receive a stable lexical item locator:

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
