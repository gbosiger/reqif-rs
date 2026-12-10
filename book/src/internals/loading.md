# Loading and Validation

```text
Compact TOML, YAML, Markdown, Rust --> generic spanned authoring syntax --+
Legacy TOML, XML --> model events --> ResourceBuilder --> local arenas --+
                                                                         |
                                                                  ResourceStore
                                                                         |
                Store::join lowers authoring, merges arenas, resolves and validates links
                                                                         |
                                                                   read-only Store
```

`load_resources` reads and parses independent resources with bounded scoped
workers. Workers own local `ResourceStore` arenas and never mutate a shared store.
Results and diagnostics retain caller resource order regardless of completion order.

`ResourceBuilder` consumes borrowed `BeginNode`, `Attribute`, `Reference`, `Payload`,
and `EndNode` events immediately. It owns copied values and provenance rather than
retaining an event log or adapter-specific DTO tree. A failed event poisons the
builder so `finish` cannot expose partial success.

`Store::join` resolves compact defaults, ownership, keys, profiles, identifiers,
and references across the complete batch. It remaps local handles, merges root and
content shells, selects inferred attribute-definition classes, and validates the
supported profile. Failure never exposes a partial `Store`.

The final store owns source text, nodes, and an identifier index. Handles are local
to the store that produced them.
