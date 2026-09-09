# Source Provenance

Model-applicable compact/legacy TOML declarations, Rustdoc declarations, and records
generated from project annotations receive an `AlternativeId`:

```text
reqif-source:<percent-encoded-path>#L<line>:C<column>
```

Lines and Unicode-character columns are one-based. Only URI-unreserved path bytes
and `/` remain literal. Explicit `alternative_id` values win the one model slot.

Alternative IDs are external identifiers. They are not globally indexed by
`Store::find`, need not be globally unique, and survive XML exchange. Root, content,
header, and attribute-value nodes receive no automatic locator.

Library callers control locator names through `LoadedSource`. Metadata-discovered
CLI paths are workspace-relative when possible; explicit inputs are relative to the
current directory when possible. Other paths remain unchanged, so locators are not
guaranteed portable across checkouts.

Generated object, relation, and hierarchy IDs are bounded UUIDv5-based identifiers.
Changing source lines moves locators but does not change generated identity. Trace
identity still depends on profile, source path/item evidence, and target.
