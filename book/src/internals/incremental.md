# Incremental Source Stores

This is a proposal for immutable, incrementally reusable source stores. The
current loader already builds source-local `ResourceStore` fragments, keeping
model events as owned arena records and retaining compact authoring syntax for
batch lowering. It has no persistent source cache or project archive. Use the
current heap join and XML exporter as the reference implementation. The case for
adding storage or changing the source boundary depends on workload measurements.

## Design Principles

- Parse each source independently.
- Preserve symbolic references in source-local normalized data.
- Resolve datatype and cross-source references through a project index.
- Expose concrete ReqIF kinds only after project-level resolution.
- Persist immutable source results; never modify an archive in place.
- Keep the existing `Store` join and XML export during migration.
- Use stable IDs for persisted relationships, never Rust pointers or `Vec`
  positions as persistent identity.

## Definition Resolution

Attribute definitions are a useful first application of the project-index
boundary.

The source-level record should retain the declaration and datatype reference:

```text
source archive:
  AD-COUNT -> datatype DT-COUNT
```

The project index resolves the referenced datatype:

```text
project index:
  DT-COUNT -> integer
  AD-COUNT -> AttributeDefinitionInteger
```

Only the resolved project view or lowering pass should emit
`Concrete(AttributeDefinitionInteger)`. Source parsers must not infer a
definition from the literal value, and they must not require declarations to be
in a particular file or order.

Today both structural TOML loading and syntax-only emission use
`UnresolvedAttributeDefinition` for definitions whose datatype is still
symbolic. The builder retains that state and `Store::join` resolves it from
the referenced datatype. A project-index design could move this resolution
before event emission; removing the event variant would require a compatibility
decision for adapter callers.

## Phase 1: Name The Source Boundary

Inventory the normalized syntax and arena records already produced in one
`ResourceStore` before the batch join. Identify whether a different representation
is needed for reuse, without changing loading behavior.

```text
source -> parser -> SourceStore -> current heap join -> Store -> XML
```

The source store should retain source provenance, declarations, native values,
symbolic references, and stable local IDs. It must not contain references into
another source's heap allocation.

Acceptance criteria:

- Existing loaders and join behavior are unchanged.
- A source store can be inspected independently in tests.
- Cross-source references still resolve through the existing join.

## Phase 2: Build A Project Definition Index

Add a batch-level index over source stores. The first implementation can be an
ordinary heap map.

```rust
struct ProjectIndex {
    sources: ...,
    datatypes: ...,
    definitions: ...,
    identifiers: ...,
}
```

The index stores lightweight locations such as `(SourceId, LocalId)`, not
copies of source records. It resolves datatype-to-definition families and
cross-source identifiers before concrete event lowering.

The loading flow becomes:

```text
parallel source parsing
        |
        v
source stores with symbolic references
        |
        v
build ProjectIndex
        |
        v
resolve and lower concrete nodes
        |
        v
current ResourceBuilder / Store join
```

This is a two-pass operation, but it remains linear in the number of source
records and references. It does not require a separate definitions TOML file.

Acceptance criteria:

- TOML, YAML, Markdown, Rust, and XML use the same resolution boundary.
- Declaration order and resource order do not affect results.
- Definition errors retain the original source locations.
- Authored lowering emits concrete definition kinds.

## Phase 3: Archive Source Stores

Add `rkyv` support to the explicit source store while initially retaining the
heap representation during parsing and joining.

```text
source -> heap SourceStore -> rkyv archive -> cache
                                  |
                                  v
                         deserialize -> current join
```

Add explicit archive and schema versions. Centralize archive validation and
opening in a storage module. Do not expose unsafe archive access throughout the
domain code.

Acceptance criteria:

- Archived and heap source stores have equivalent logical contents.
- Corrupt or incompatible archives are rejected cleanly.
- Existing XML output remains unchanged.

## Phase 4: Add Immutable Cache Reuse

Use a stable cache key based on:

```text
source bytes
parser version
source-store schema version
relevant configuration
```

Use BLAKE3 or another explicitly stable hash. Write objects to temporary files,
validate them, and publish them with an atomic rename.

```text
cache hit  -> reuse source archive
cache miss -> parse, normalize, archive
```

Rebuilding one source must not reparse or rearchive unrelated sources.

## Phase 5: Add Stable IDs And A Manifest

Introduce stable `SourceId` and local entity IDs. Persist relationships as IDs,
not pointers or arena indexes whose meaning can change after reconstruction.

Add a manifest mapping logical source identity and cache key to immutable object
hashes. The manifest should be replaceable atomically and should identify the
configuration and format versions used to create it.

## Phase 6: mmap-backed Read Access

Open immutable source archives read-only with `memmap2` where measurements show
that it helps. Provide a storage-layer API such as:

```rust
trait SourceStoreProvider {
    fn get(&self, id: SourceId) -> Result<SourceStoreView<'_>>;
}
```

Keep mmap lifetimes and archive validation inside the storage layer. Initially,
it is acceptable for the provider to deserialize into heap values for existing
consumers.

## Phase 7: Project View

Introduce a logical view over source archives and the project index:

```text
source archives + ProjectIndex -> ProjectView
```

`ProjectView` should resolve IDs lazily and provide domain-oriented traversal
without requiring all source payloads to be copied into one heap allocation.

The existing `Store` can remain an adapter target during this phase.

## Phase 8: Migrate Consumers

Migrate checks and analysis passes to `ProjectView` one at a time. Keep the
current heap join as a compatibility path until each consumer has equivalent
tests.

Then migrate XML export:

```text
ProjectView -> XML
```

Compare output and semantic references with the existing exporter before
retiring the old path.

## Phase 9: Derived Stores

Persist expensive global analyses separately from source archives:

```text
source archives + project index
        |
        +-> symbol index
        +-> traceability index
        +-> duplicate analysis
```

Each derived archive records its input object hashes, configuration hash, and
analysis version. Recompute only derived stores whose inputs changed.

## Performance Model

The first useful milestone avoids reparsing unchanged sources while preserving
the current join:

```text
hash each source
    |
    +-- unchanged -> load cached SourceStore
    |
    +-- changed   -> parse and archive SourceStore
    |
    v
build ProjectIndex
    |
    v
current heap join and XML export
```

The indexing pass is expected to remain linear in source records and
references. The index should store locations rather than duplicate payloads.
Benchmark before changing worker limits, interning, or archive layout.

## Testing Milestones

- Identical inputs produce identical source-store contents.
- A second run reuses unchanged source archives.
- Changing one source does not invalidate unrelated source objects.
- Parser, archive, and configuration version changes invalidate caches.
- Corrupt archives rebuild or fail diagnostically, never produce partial data.
- Cross-source definition resolution is order-independent.
- Concrete definition/value kinds match the resolved datatype.
- Existing heap join and XML output remain compatible throughout migration.
- Concurrent cache publication is safe and deterministic.

## Non-goals For The First Implementation

- A mutable mmap database.
- One enormous `rkyv` archive for the whole product.
- Replacing every heap structure immediately.
- Removing the current join before compatibility is demonstrated.
- Making source archives contain fully resolved cross-source concrete nodes.
- Incremental global analysis before source-level caching is stable.
