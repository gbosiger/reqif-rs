# ReqIF Schema and TOML Authoring

This workspace is an early implementation of a ReqIF 1.2 toolchain. It currently
provides a static schema, schema traversal, and source/parser scaffolding. It does
not yet parse TOML into a document, validate document instances, or write XML.

## Compile-Time Model

`reqif-core/src/model/nodes/mod.rs` is the single registry of schema classes.
A declaration generates a marker type, a `ReqIfNodeKind` variant, and its
descriptor. Classes declare a direct base and **local** properties only.
Inherited attributes and associations are resolved centrally, rather than copied
into each subclass. The current class hierarchy needs only single inheritance.

Rust constant evaluation checks the built-in registry on every build, including
`cargo check`. It rejects inheritance cycles, concrete base classes, duplicate
or redeclared inherited properties, non-identifiable reference targets,
associations without concrete targets, and mismatched default-value/definition
classes. These are consistency checks, not an automatic proof of conformance to
the normative ReqIF specification.

Marker types also allow clients to declare compile-time checked schema edges:

```rust
use reqif_core::model::{
    kinds::ReqIfAssociationRole as R,
    nodes::{ReqIfContent, ReqIfDatatypeDefinitionString},
    schema::SchemaEdge,
};

const STRING_DATATYPE: SchemaEdge<ReqIfContent, ReqIfDatatypeDefinitionString> =
    SchemaEdge::new(R::Datatypes);
```

A wrong role or target class makes this const declaration fail to compile.
Calling `SchemaEdge::new` in ordinary runtime code instead checks at runtime.
Compile-fail doctests exercise the rejected cases.

Association roles distinguish properties with the same target class: source and
target, or XHTML value and original value. Containment is recorded in one
direction; owner indexes should be derived from document containment, not stored
as independently writable inverse references. Local and global references are
distinct, since global references need not resolve inside the same document.

`SchemaCursor` uses the same metadata for dynamically selected paths. It accepts
concrete subclasses in abstract containment slots, retains incoming roles in its
path, and refuses to descend through references or into abstract classes. It can
consume const-checked edges, but its current position still needs a runtime check.

## Validation Boundary

Compile-time schema checks cannot validate TOML read at runtime. A future document
builder still needs to check identifier syntax and uniqueness, resolve local
references, apply an external-reference policy, count occurrences, enforce
datatype bounds and enumeration membership, and validate type/attribute ownership.
The cursor is not a document validator and does not count occurrences.

The intended conversion pipeline is:

```text
source -> TOML authoring data with spans -> resolution and validation
       -> validated document -> ReqIF XML
```

Keep authoring defaults and syntax in `reqif-toml`; keep format-independent
document rules in `reqif-core`. Add a composed document representation when
implementing this pipeline, rather than treating the zero-sized schema markers
as document instances. Avoid introducing storage backends before there is a
concrete document builder to store.

The draft in [AGENTS.md](AGENTS.md) is tested as TOML, including nested ownership
with multiple enumeration and spec-type declarations. These tests check the
authoring structure, not ReqIF validity. Defaults for omitted `last_change` and
enumeration `other_content` remain undecided. The document's specification version
also needs to be distinguished from the XML header version: the published
[ReqIF XSD](https://www.omg.org/spec/ReqIF/20110401/reqif.xsd) fixes the latter to
`1.0`. XHTML and extension payloads will require namespace-aware XML handling.

## Checks

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```
