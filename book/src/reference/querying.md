# Querying a Store

The validated `Store` exposes a read-only, format-independent arena API. Query
objects of an exact concrete kind, locate globally identified declarations, and
follow resolved associations:

```rust,ignore
use reqif_core::{
    model::kinds::{
        ReqIfAssociationKind as R, ReqIfAttributeKind as A,
        ReqIfNodeKind as N,
    },
    store::Store,
};

fn print_statements(store: &Store) {
    let Some(statement) = store.find("ATTR-STATEMENT") else {
        return;
    };

    for (_, object) in store.of_kind(N::SpecObject) {
        for child in object.children().iter().filter(|c| c.role == R::Values) {
            let value = store.node(child.node).unwrap();
            if value.reference(R::Definition) == Some(statement) {
                println!(
                    "{}: {}",
                    object.string(A::Identifier).unwrap(),
                    value.string(A::TheValue).unwrap()
                );
            }
        }
    }
}
```

- `of_kind` selects one exact concrete kind, not its subclasses.
- `find` resolves a model identifier; external alternative IDs are not indexed.
- `node` retrieves a record by its arena-local `NodeId`.
- `reference` follows a validated association role.
- `string` retrieves a textual scalar attribute.
- `children` traverses containment and retains each child's incoming role.

Do not reuse a `NodeId` with another store. Keep project policy and output adapters
outside loading; both can consume `&Store` without mutating it.
