# Querying a Store

## Library quickstart

The [tested `reqif_toml::load` example][load-example] loads two compact TOML
fragments, joins them into one document, and follows a relation to a requirement
in the other fragment. It uses `reqif-toml` to load each `LoadedSource` and
`reqif-core` to join the resources and query the resulting `Store`.

In a Cargo project with access to the repository, add both crates from the same
Git URL and revision. If GitHub requires authentication, configure your Git
credential helper and set `CARGO_NET_GIT_FETCH_WITH_CLI=true` when running Cargo.

```toml
[dependencies]
reqif-core = { git = "https://github.com/gbosiger/reqif-rs.git", rev = "5bd329bb9ea124dd3a165885f9493e4c5cc8722c" }
reqif-toml = { git = "https://github.com/gbosiger/reqif-rs.git", rev = "5bd329bb9ea124dd3a165885f9493e4c5cc8722c" }
```

For a local checkout that contains the revision, replace the `git` URL in **both**
entries with `file:///absolute/path/to/reqif-rs` and keep the same `rev`.
Copy the example into `src/main.rs` and run `cargo run`. From the ReqIF workspace,
`cargo test -p reqif-toml --doc --locked` runs the example as a doctest.
To read it locally, run `cargo doc -p reqif-toml --no-deps --locked` and open
`target/doc/reqif_toml/fn.load.html`.

Try changing `target = "REQ-SYSTEM"` in the second fragment to
`target = "REQ-MISSING"`. Both fragments still parse, but `Store::join` returns a
diagnostic for `design.toml` at the target value and no validated store.
`Diagnostic::location` gives the original source path and, when available, a
UTF-8 byte range into the original input.

[load-example]: https://github.com/gbosiger/reqif-rs/blob/5bd329bb9ea124dd3a165885f9493e4c5cc8722c/crates/reqif-toml/src/lib.rs#L42-L95

## Consumer and adapter entry points

For in-memory input, pass a `LoadedSource` to the loader for that format.
For files, pass `LoadRequest`s with the appropriate adapters to `load_resources`;
it returns fragments or diagnostics in request order regardless of worker
completion order. Pass the unjoined `ResourceStore` fragments together to
`Store::join`. Join validates the document within the supported profile and
resolves links across fragments. A failed join returns diagnostics without a
partial `Store`.

Use the read-only `Store` API for project policies, reports, and output. The
`ResourceLoader` and `EventSink` traits, `ResourceBuilder`, model events, and
generic spanned authoring syntax are for [input adapters](../internals/adapters.md).
Consumers of existing formats do not need to construct events or edit a
fragment's authoring syntax.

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

- `of_kind` filters `nodes()` by exact concrete kind, without adding subclasses
  or changing iteration order. The results are not sorted by identifier; sort
  them explicitly when a report requires a particular order.
- `find` looks up an exact identifier in the joined document's index of the header
  and identifiable model nodes. It does not look up names or alternative IDs.
- `node` retrieves a record by its store-local `NodeId`. Do not persist a handle
  or pass it to another store; the same handle can designate an unrelated node
  there. To look up the same authored declaration after a new load, use its
  identifier if it still exists.
- `reference(role)` returns the first resolved target for that role, or `None`
  if there is none. For a role with multiple targets, filter `references()` by
  `Reference::role` and use each record's `resolved` handle. Reference records
  also carry the target identifier and source location.
- `children()` lists containment edges with each child's incoming role.
- `attribute()` reads a stored scalar; `string()` borrows the text of a string
  or date-time scalar.
