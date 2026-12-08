# Querying a Store

## Library quickstart

The [tested `reqif_toml::load` example][load-example] loads two compact TOML
fragments, joins them into one document, and follows a relation to a requirement
in the other fragment. It uses `reqif-toml` to load each `LoadedSource` and
`reqif-core` to join the resources and query the resulting `Store`.

In a Cargo project with access to the repository, add both crates from the same
Git URL and revision. The SSH URL below corresponds to the repository's
configured Git remote:

```toml
[dependencies]
reqif-core = { git = "ssh://git@github.com/gbosiger/reqif-rs.git", rev = "a700f8119476d060ca7a1269923b1331e4adfab0" }
reqif-toml = { git = "ssh://git@github.com/gbosiger/reqif-rs.git", rev = "a700f8119476d060ca7a1269923b1331e4adfab0" }
```

For a local checkout that contains the revision, replace the `git` URL in **both**
entries with `file:///absolute/path/to/reqif-rs` and keep the same `rev`.
Copy the example into `src/main.rs` and run `cargo run`. From the ReqIF workspace,
`cargo test -p reqif-toml --doc --locked` runs the example as a doctest.
To read it locally, run `cargo doc -p reqif-toml --no-deps --locked` and open
`target/doc/reqif_toml/fn.load.html`.

[load-example]: https://github.com/gbosiger/reqif-rs/blob/master/crates/reqif-toml/src/lib.rs

## Read-only queries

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
