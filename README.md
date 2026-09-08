# ReqIF Requirements Tooling

This workspace is an early implementation of a ReqIF 1.2 toolchain. It currently
provides a compile-time checked schema and an executable input-to-store pipeline
for a deliberately limited ReqIF subset. Compact TOML, native Rust declarations,
and ReqIF XML can be loaded concurrently, joined, validated, queried, and exported
as XML. The Clap-based `cargo-req` CLI provides `check` and `export` commands.
Database outputs and Lua integration remain deferred.

## Run It

From the workspace root, select a document root:

```sh
cargo run -p cargo-req -- --package reqif-coverage-demo check
cargo run -p cargo-req -- --package reqif-generic-demo export --format xml --output target/generic-demo.reqif
```

Both examples are independent document roots with their own explicit headers. Use
`--workspace` to validate all marked roots separately; it cannot merge them into one
ReqIF document. Install the Cargo subcommand locally from this checkout:

```sh
cargo install --path crates/cargo-req
cargo req --package reqif-coverage-demo check --jobs 4
cargo req --package reqif-generic-demo export --format xml --output target/generic-demo.reqif
```

The installed binary also accepts direct invocation as `cargo-req check`.
See [the CLI README](crates/cargo-req/README.md) for more examples.

Without `--input`, discovery runs `cargo metadata --no-deps`, using
`--manifest-path Cargo.toml` if supplied or Cargo's normal current-directory search:

```toml
[workspace.metadata.req]
files = ["requirements/project.toml"]

# In a workspace member's manifest:
[package.metadata.req]
root = true
sources = true
files = ["requirements/document.toml", "requirements.toml"]
includes = ["shared-requirements"]
```

Each root's files are relative to its manifest directory and retain their order.
The ReqIF header is ordinary content in those files, and the assembled root must
contain exactly one. `includes` names explicit headerless workspace fragments;
Cargo dependencies are not followed. Rust source scanning
is opt-in: package `sources = true` enables that member, including a root package;
workspace `sources = true` enables all members. Package `sources = false` does not
override workspace enablement. Without either flag, only configured files load.
A `req` table may omit `files` when `sources = true` or includes provide its content.

Enabled members recursively scan physical `.rs` files in `src`, `tests`,
`examples`, and `benches`, plus each Cargo target's `.rs` entry file, excluding
build scripts. Missing standard directories are allowed. Custom target parents
and siblings are not scanned; `target`, `.git`, and symlink directories are not
traversed. Discovered paths are sorted lexically and appended after all configured
workspace/member files. Canonical paths, including symlink files, are deduplicated
in first-seen order. Marker-free files still count as resources and must parse.

This is not module resolution: unreferenced files and all parsed `cfg` branches
participate. No build scripts or macros run; `include!`, generated sources, and
`#[path]` modules are not followed. Modules outside standard directories must be
listed in `files` unless they are Cargo target entry files. TOML remains explicit;
manifests and unrelated TOML are not scanned as ReqIF. Malformed metadata, empty
discovery, inaccessible files, and unknown extensions are errors.

Repeatable `--input FILE` overrides metadata discovery and source scanning entirely; explicit paths
are relative to the current working directory and retain argument order. Supported
extensions are `.toml`, `.rs`, `.reqif`, and `.xml`. Stdin input is not supported;
`--input -` is not a stdin selector. Options work before or after the subcommand,
including repeated inputs across it. `--jobs` limits concurrent resource loaders,
must be nonzero, and defaults to available parallelism.

`check` loads and joins the batch, then prints resource, `SpecObject`, and
node counts (the CLI labels all `SpecObject`s "requirement objects"). It does not
run project-specific policy checks. `export` validates
before calling `reqif_xml::write`; XML is the only format and is the default.
Output defaults to stdout (`--output -`); diagnostics go to stderr. File output
uses a temporary file in the destination's existing parent directory, writes and
flushes it, then atomically persists it. Existing output is preserved on validation
or serialization failure. Canonical output paths that alias an input, including
symlink aliases, are rejected. This is not a crash-durability guarantee or protection
against concurrent filesystem changes; the canonical-path check is not a general
hard-link identity check.

`requirements/project.toml` defines the document header, shared types, and five
requirements. `crates/reqif-rust/src/lib.rs` contributes two more requirements
using `#[reqif_macros::reqif_spec(...)]` on its existing loader struct and function.
Their values use the
`statement` and `verification` keys declared in the shared compact TOML.
Compilation validates literal syntax; the source loader and join validate the
authored document across resources.
The coverage demo adds `requirements.toml`, `src/lib.rs`, and the marker-free
`tests/policy.rs` through its package metadata and opt-in source scan. Its TOML
defines project-owned requirement/coverage types and annotation profiles; its Rust
source declares one requirement and generates two coverage objects and two typed
relations from project annotations. The two tooling attributes add two source
alternative-ID nodes; the demo adds twelve (seven TOML and five Rust). Standalone
TOML loading also adds locators to the tooling requirements and shared declarations
where the model supports `AlternativeId`, but not to the header.
The workspace TOML supplies the single explicit header. Raw TOML markers remain
supported for compatibility but are not used by the primary authoring examples.

The project integration test loads Rust objects before their TOML definitions,
checks identical results with different worker counts, and runs a project policy
requiring nonempty statements and verification references. Verification references
are currently ordinary text, not an implemented test/requirement trace graph.

## Authoring

Define shared types in compact TOML, then author objects either in TOML or beside
Rust code. This complete TOML document needs no boilerplate header or timestamps:

```toml
[reqif]
datatype = [{id = "DT-TEXT", kind = "string"}]
attribute-definition = [{id = "AD-TEXT", key = "text", datatype = "DT-TEXT"}]
spec-object-type = [{id = "SOT-REQ", attributes = ["AD-TEXT"]}]
spec-object = [{id = "REQ-001", type = "SOT-REQ", values = {text = "Users shall be able to log in."}}]
specification = [{id = "SPEC", children = ["REQ-001"]}]
```

Arrays of tables such as `[[reqif.datatype]]` are equivalent. Declarations can
reference later resources in the same batch. Each attribute definition must have
exactly one owning type through `attributes`: definitions are not cloned for
multiple types. Its `key` is unique within that type and selects entries in
`values`. Unknown fields, unknown value keys, duplicate IDs, and ambiguous
ownership are errors, not ignored extensions.

`specification.children` lists object IDs and creates hierarchy nodes with
deterministic `H_<uuid>` IDs hashing the specification ID, child index, and object ID.
Omitting its `type` generates the empty `REQIF-SPECIFICATION-TYPE`; this is not
inference from declaration order. Relations use `reqif.spec-relation` with `id`,
`type`, `source`, and `target`; the type must name a declared
`reqif.spec-relation-type`. There is no magic built-in `refines` type.

To declare the example object in Rust instead, remove its TOML `spec-object`
entry and load this source together with the shared TOML types:

```rust
#[reqif_macros::reqif_spec(
    id = "REQ-001", type = "SOT-REQ",
    values(text = "Users shall be able to log in.")
)]
fn login() {}
```

No macro is required for a documented declaration. An exact Rustdoc fence on the
same supported item is equivalent and uses TOML-style fields:

```rust
/// ```reqif-spec
/// id = "REQ-001"
/// type = "SOT-REQ"
/// values = { text = "Users shall be able to log in." }
/// ```
fn login() {}
```

`reqif-relation` fences similarly declare `id`, `type`, `source`, and `target`.
Only those exact fence tags are collected, with one fence per ordinary item or impl
method; they cannot be combined with a direct `reqif_spec` or `reqif_relation` attribute.
Put a fence inside a Rustdoc HTML comment to keep its declaration out of rendered
prose, then add the relevant IDs as an ordinary final documentation line. Static
collection still sees the source fence. See `examples/generic-demo` for the complete
pattern.

Depend on `reqif-macros` under that name. Generic attributes return the existing
application item unchanged: no requirement constants, generated structs, runtime
code, or application dependency on `reqif-core` are needed. Compilation checks
literal syntax, not the model, profiles, references, or requirement satisfaction.

For a complete trace example, load the following TOML and Rust together instead
of the examples above. Every datatype, definition, and type used here is included:

```toml
[reqif]
datatype = [{id = "DT-TEXT", kind = "string"}]
attribute-definition = [
    {id = "AD-TEXT", key = "text", datatype = "DT-TEXT"},
    {id = "AD-KIND", key = "kind", datatype = "DT-TEXT"},
    {id = "AD-NOTE", key = "note", datatype = "DT-TEXT"},
]
spec-object-type = [
    {id = "SOT-REQ", attributes = ["AD-TEXT"]},
    {id = "SOT-COVERAGE", attributes = ["AD-KIND"]},
]
spec-relation-type = [{id = "SRT-IMPLEMENTS", attributes = ["AD-NOTE"]}]

[reqif.annotations.implementation]
type = "SOT-COVERAGE"
relation_type = "SRT-IMPLEMENTS"
values = {kind = "implementation"}
relation_values = {note = "Static implementation evidence"}
```

```rust
#[reqif_macros::reqif_spec(
    id = "REQ-001", type = "SOT-REQ",
    values(text = "Users shall be able to log in.")
)]
#[reqif_macros::trace(profile = "implementation", target = "REQ-001")]
fn login() {}

#[reqif_macros::reqif_spec(id = "CODE-LOGIN", type = "SOT-COVERAGE",
    values(kind = "manual evidence"))]
#[reqif_macros::reqif_relation(
    id = "REL-LOGIN", type = "SRT-IMPLEMENTS",
    source = "CODE-LOGIN", target = "REQ-001",
    values(note = "Explicit endpoints")
)]
fn login_evidence() {}
```

`trace` creates an ordinary object of profile `type` and a relation of
`relation_type` whose `Source` is that generated object and `Target` is the
declared target `SpecObject`. `values` supplies object scalar values;
`relation_values` supplies relation scalar values and requires `relation_type`.
Profiles are validated even when unused. Optional legacy `target` and `evidence`
select distinct string keys on the object for the target ID and source-path/item
text; object-only legacy profiles require both keys when `relation_type` is absent.
Direct `reqif_relation` declarations always specify `id`, `type`, `source`, and
`target`, with an explicitly declared relation type.

Project proc macros can forward to generic `trace`. The
[coverage demo](examples/coverage-demo/README.md) owns `implements` and `tests` in
`examples/coverage-demo/macros`, not in the generic library. Its TOML registers
`macros = ["implements", "reqif_coverage_demo_macros::implements"]` under
`[reqif.annotations.demo-implements]` (and corresponding `tests` spellings under
`demo-tests`). Registration matches exact paths or explicitly listed bare names,
not imports or aliases. These demo macros take one string ID, preserve the item,
and forward to their named trace profile. The project `tests` macro does not add
`#[test]` or run anything.

### Source Locators

Standalone TOML loading adds an `AlternativeId` to every compact or legacy authored
declaration whose model class supports it. Direct generic Rust objects and relations,
and both records generated by a trace, also receive an `AlternativeId` containing
`reqif-source:<percent-encoded-path>#Lline:Ccolumn`. Line and Unicode-character
column are one-based at the original declaration span (the attribute start for Rust,
including project annotations); source byte spans retain UTF-8, CRLF, BOM, and shebang positions.
URI-unreserved path bytes and `/` remain literal. An explicit `alternative_id`
on a direct declaration wins: the model has one alternative-ID slot. Its external
identifier is not globally indexed by `Store::find` and need not be globally unique.
XML export/import preserves these locators.

Root, content, header, and attribute-value nodes do not support this slot and receive
no automatic locator. Public TOML `emit`/`emit_at` do not inject provenance: an
extracted buffer lacks the original source lines. Raw Rust TOML compatibility
markers and wrappers use this emission-only path and receive no automatic locators;
legacy `reqif!` declarations also receive none.

Library callers control locator paths through their loaded source names. For
`cargo req` metadata discovery, paths below the workspace root are made
workspace-relative; explicit `--input` paths below the current directory are
made current-directory-relative. Paths outside those roots remain unchanged,
so cross-checkout portability is not guaranteed. Generated object
`C_<uuid>`, relation `R_<uuid>`, and hierarchy `H_<uuid>` IDs are 38 characters.
They use UUIDv5 with the fixed URL namespace, hashing length-delimited UTF-8
components (u64 big-endian byte lengths), the `cargo-reqif2 generated identity`
domain, and the prefix. Trace components are profile, source-path/item evidence,
and target; hierarchy components are specification ID, child index, and object ID.
These bounded hashes replace huge reversible UTF-8 hex IDs, changing previously
exported experimental generated IDs. Line/column changes affect locators, not
identity; trace IDs remain caller-source-path dependent. Query types and resolved
associations rather than hard-coding generated IDs.

### Defaults

Compact declarations default `last_change`, and generated headers default
`creation_time`, to `1970-01-01T00:00:00Z`, never the current clock. Override the
batch defaults explicitly:

```toml
[reqif.defaults]
last_change = "2026-09-08T00:00:00Z"
creation_time = "2026-09-08T00:00:00Z"
identifier = "DOC-PROJECT"
title = "Project requirements"
max_length = 4096
```

These five keys are the supported defaults. `identifier` and `title` configure
the generated header, not object IDs/names. A compact batch with no explicit
header in any resource gets one header (`DOC-REQIF`, title `Requirements`, version
`1.2`, tool/source tool `cargo-reqif2` unless configurable fields are overridden).
An explicit header suppresses generation; multiple explicit headers still fail.
Equal defaults across resources are accepted; conflicting defaults fail. Explicit
declaration fields take precedence. Legacy structural input still needs its
required fields and timestamps; compact defaults do not repair it.

Omitted string `max_length` is `i64::MAX` unless configured. Omitted integer bounds
are `i64::MIN` and `i64::MAX`; real bounds are `-f64::MAX` and `f64::MAX`, with
`accuracy = 16`. Set numeric constraints on each datatype, not in defaults.
These are deterministic authoring conveniences, not project policy.

## Loading and Stores

```text
Compact TOML / native Rust --> generic spanned authoring syntax --\
Legacy TOML / XML --> model events --> ResourceBuilder arenas ----+
                                                               |
                         Store::join: batch authoring resolution
                           --> model events --> ResourceBuilder
                           --> merge arenas + validate references/values
                                                               |
                                        read-only Store + provenance
                                                               |
                                        custom checks / XML exporter
```

- `ResourceLoader` accepts an owned `LoadedSource` and returns a `ResourceStore`
  or diagnostics. All three adapters emit the same backend-independent operations:
  `BeginNode`, `Attribute`, `Reference`, `Payload`, and `EndNode`. The production
  `ResourceBuilder` consumes borrowed events immediately through `EventSink`,
  retaining owned values and provenance, not a ReqIF DTO tree or buffered event log.
  Compact TOML and native Rust first retain generic spanned syntax declarations
  from `reqif-core::authoring`. At join, the cross-resource resolver applies
  defaults, resolves ownership, symbols, keys, and profiles, then emits model
  events. These syntax records are not a duplicate ReqIF structural schema.
- `load_resources` reads/parses resources with a bounded number of scoped workers.
  Workers do not mutate a shared document store. Results and diagnostics are
  ordered by the supplied resource list, not scheduling or file completion order.
- Each resource has a local arena of generic nodes with attributes, children,
  symbolic references, payloads, and parent handles. `Store::join` remaps local
  `NodeId`s into the document arena and merges resource root/content shells into
  one canonical root and content node. It indexes all declarations before
  resolving references, including references into later resources.
- Untagged nested attribute definitions emit `NodeClass::AttributeDefinition`,
  a builder-only inferred class. At join, their datatype reference selects the
  concrete definition class through the model's `Type` association. The selected
  class's properties and targets are rechecked; validated nodes are all concrete.
- A batch represents **one document**, not a merge of independently complete
  documents. Exactly one header must remain after compact generation; conflicting explicit
  languages and duplicate IDs are errors, never last-writer-wins overrides.
- Loading errors discard the batch. Join errors return diagnostics without
  exposing a partial validated `Store`. Backend panics remain programming errors.
- The final store owns source text, the arena, and a deterministic identifier
  index. Generic queries expose shared references only; handles belong to the
  arena that returned them and must not be reused across stores.

The current join checks global identifier uniqueness and XML NCName syntax,
RFC3339 timestamps, authored version `1.2`, reference existence/category,
attribute ownership, duplicate values, string lengths in Unicode characters,
numeric constraints, and XHTML content.
Structural checks use inherited model metadata for scalar types, cardinalities,
containment, reference roles/targets, and payload kinds. The resolver consults
each concrete kind's associations, not three hard-coded const schema edges.

For example, query the project's statements through the generic arena API:

```rust
use reqif_core::{
    model::kinds::{
        ReqIfAssociationRole as R, ReqIfAttributeKind as A, ReqIfNodeKind as N,
    },
    store::Store,
};

fn print_statements(store: &Store) {
    let Some(statement) = store.find("ATTR-STATEMENT") else { return };
    for (_, object) in store.of_kind(N::SpecObject) {
        for child in object.children().iter().filter(|c| c.role == R::Values) {
            let value = store.node(child.node).unwrap();
            if value.reference(R::Definition) == Some(statement) {
                println!("{}: {}", object.string(A::Identifier).unwrap(),
                    value.string(A::TheValue).unwrap());
            }
        }
    }
}
```

`of_kind` matches an exact concrete kind, not its subclasses. `find` returns a
`NodeId`, `node` retrieves its record, and `reference` follows a resolved role.

This intentionally starts with ordinary owned strings and an in-memory index.
It avoids shared interning locks and backend-specific stores. Before changing this
for performance, measure parse time, join time, query throughput, peak memory,
resource count/size, and worker count separately. Bounded workers do not bound
total document memory, and a fresh scoped pool is created per batch. Compact
resolution retains syntax and clones owned sources/values during lowering; this
implementation offers no zero-copy or bounded-memory performance guarantee.

## Supported Input

The validated profile supports headers, string/boolean/integer/real/date/XHTML
datatypes and their definitions/values, object types and objects, specification
types and specifications/hierarchy, relation types and relations, and relation-group
types. Enumeration, relation-group instances, and tool-extension payloads remain
unsupported. A successful syntax emission or resource build is not a validated
document. The old flat `[[requirement]]` spelling is not used.

Native scalars are interpreted through the resolved definition's datatype, not
guessed from literal shape. Boolean/integer/real values use native literals;
dates use RFC3339 strings (TOML also accepts datetime literals). Integer literals
can supply real values. A date-looking string remains text for a string datatype.
XHTML uses strings normalized to namespace-qualified XHTML content, with
conservative validation rejecting malformed/unsafe or unsupported markup, foreign
namespaces, DTDs, and processing instructions. It is not full XHTML/ReqIF XSD
validation, a browser sanitizer guarantee, or support for arbitrary XML payloads.

Rust accepts literal maps/arrays and unsuffixed strings, booleans, `i64` integers,
and finite `f64` numbers, not arbitrary expressions, calls, interpolation, or
evaluation. Bare `reqif_spec`, `reqif_relation`, and `trace`, and their exact
`reqif_macros::` paths (optionally leading `::`), are reserved collector names.
There are no `spec_object` or `spec_relation` attribute aliases; TOML role keys are unchanged.
Ordinary item attributes and impl methods are collected, not fields, variants,
parameters, expressions, trait methods, or associated constants. Other attributes
are retained as pending candidates until batch profile registration is known;
unregistered candidates are ignored, including their argument-parse errors.
Reserved generic syntax errors are immediate. Imports, aliases, reexports,
shadowing, and arbitrary macro expansion are not resolved. See
[Rust authoring](crates/reqif-rust/README.md) for full boundaries.

### Compatibility Markers

`reqif!` constants of type `reqif_core::Requirement` and the library's
`reqif_macros::implements` / `reqif_macros::tests` are deprecated compatibility,
not the primary API (no Rust deprecation warnings are emitted). `reqif!` expands
to an ID-bearing expression; at module scope it needs a const initializer, not a
standalone invocation. Only direct item-const initializers register authoring
symbols. Bare legacy annotation names fall back to same-named profiles when not
explicitly registered by a project; exact library paths retain legacy behavior.
Generic item attributes do not register the application's item name as a symbol;
use string IDs. See the Rust README for compatibility symbol resolution rules.

Rust collection selects the exact qualified paths `reqif_macros::requirements!`
and the retained `reqif_core::requirements!`, optionally prefixed by `::`.
Direct markers accept one unsuffixed raw string literal, an optional trailing
comma, and any Rust macro delimiter. The new `reqif-macros` marker checks only
that macro argument syntax and expands to nothing: compilation is not TOML
validation or domain proof. Loading and `Store::join` remain necessary.

A `macro_rules!` definition annotated with `#[reqif_macros::wrapper(covers)]`
registers an envelope `name! { covers = RAW_STRING; ITEMS... }`, where the literal
contains a TOML fragment and the remainder is zero or more Rust items. The field
name is chosen by the attribute, not a built-in coverage keyword. This does not
support arbitrary shorthand such as `covers = ["REQ-001"]`. The attribute checks
one identifier and a `macro_rules!` definition, returning the definition unchanged;
it does not inspect or rewrite its rules. The author must implement the envelope
grammar and may forward the literal to the direct marker or discard it.

Registrations must be visible outside macro bodies in the same parsed file;
invocations must be unqualified. Registration is file-wide, not lexical scope
resolution: aliases, imports, and shadowing are not resolved, and duplicate names
are rejected. The collector visits envelope items recursively, including function
bodies, but never reads macro templates or expands macros. Unregistered opaque
macro bodies remain unvisited. No code is executed, modules or `include!` resolved,
or `cfg` evaluated; all parsed branches, including `#[cfg(test)]`, are collected.
Source positions are
translated back into the original Rust bytes, including UTF-8, CRLF, BOM, and
shebang handling. Node spans come from the syntax tree's table ranges, starting
at headers for explicit tables. Scalar attributes and reference strings have
their own fine-grained value spans, including individual reference-array entries;
unknown-field diagnostics use key spans. Missing-property diagnostics use the
node location rather than inventing a field location. `emit_at` uses `OffsetSink`
to shift all event spans uniformly and forwards sink diagnostics unchanged. The
Rust loader emits every extracted fragment into one builder for the original file.

The first draft in [AGENTS.md](AGENTS.md) is retained as a legacy TOML containment
fixture, not an executable document. It includes unsupported families and omits
required legacy timestamps. Raw markers and registered wrappers remain compatible,
but compact TOML and native Rust are the primary authoring forms.

## Compile-Time Model

`reqif-core::model` is the sole structural authority for adapters, builders, and
join validation. `crates/reqif-core/src/model/nodes/mod.rs` is the single registry
of schema classes.
A declaration generates a marker type, a `ReqIfNodeKind` variant, and its
descriptor. Classes declare a direct base and **local** properties only.
Inherited attributes and associations are resolved centrally, rather than copied
into each subclass. The current class hierarchy needs only single inheritance.

The TOML adapter walks a generic, span-preserving `toml_edit` syntax tree, not
ReqIF-shaped deserialization DTOs. `crates/reqif-toml/src/bindings.rs` defines only
authoring spellings/aliases and family discriminators. It does not duplicate
required fields, scalar types, cardinalities, or association shape. Const checks
verify discriminator subclass/containment compatibility and the inferred
attribute-definition containment slot against the core model.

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

Compile-time schema checks cannot validate files read at runtime. `Store::join`
is the runtime boundary for the supported subset; `SchemaCursor` still only checks
class/role compatibility, not occurrence counts or document values. Success is not
yet a proof of XML serializability or full ReqIF conformance.

`reqif_toml::emit` and `emit_at` translate syntax into a caller-provided sink;
`load` uses `ResourceBuilder` and finishes an unjoined resource. The builder
checks model structure as events arrive and nodes close. A failed emit permanently
poisons it, so ignoring a sink error cannot make `finish` return partial success.
Recording-sink tests exercise syntax emission independently of instance validity.

## XML Exchange

`reqif-xml` provides `XmlLoader`, `load`, and `emit` for input, and
`write(&Store, impl Write)` for output. The namespace-aware XML frontend emits the
same core events and retains original UTF-8 byte positions; DTDs are disabled.
Loading returns an unjoined resource, so `Store::join` remains the semantic boundary.

XML exchange supports the validated primitive/XHTML profile, specifications and
hierarchy, relations, supported defaults, and alternative IDs. Enumeration,
relation-group instances, and tool-extension payloads remain unsupported. XHTML
is normalized and conservatively validated, not checked against the full XSD.
Unsupported content is rejected, not silently preserved or discarded.

The writer emits UTF-8 XML in the ReqIF namespace and maps authored/model version
`1.2` to XML header version `1.0`, as fixed by the published
[ReqIF XSD](https://www.omg.org/spec/ReqIF/20110401/reqif.xsd). The loader maps that
XML version back to `1.2`. Before writing, the exporter checks supported nodes,
attributes, associations, payloads, and XML 1.0 characters. It escapes text and
preserves tabs and line endings with numeric character references. The library
writer does not flush; an I/O failure can leave partial output, particularly on
stdout. The CLI's temporary-file handling protects file destinations.

The standard alternative-ID encoding repeats the tag name for the association
wrapper and its contained record, not multiple alternative IDs on one owner:

```xml
<ALTERNATIVE-ID>
  <ALTERNATIVE-ID IDENTIFIER="reqif-source:src/lib.rs#L14:C1"/>
</ALTERNATIVE-ID>
```

Generated endpoint identifiers may look opaque, but exported `SOURCE` and `TARGET`
references name actual `SPEC-OBJECT` identifiers validated at join. They are real
links, unlike the project's textual `verification` values.

Neither CLI command performs XSD validation or invokes an external XML verifier.
Core validation and XML preflight are not a claim of full ReqIF conformance.

## Custom Checks and Outputs

For now a custom check is just a Rust function taking `&Store` and returning
`Vec<Diagnostic>`. See `crates/reqif-rust/tests/project.rs`: it demonstrates a
policy rejecting an otherwise valid document. This keeps domain validation
separate from an organization's requirement-writing rules.

The [coverage demo](examples/coverage-demo/README.md) uses documented
`#[reqif_macros::spec(...)]` and `#[reqif_macros::relation(...)]` attributes on its
public `addition` module, a software-level `spec` on `Adder`, plus project-owned
`#[reqif_coverage_demo_macros::implements("SWS-DEMO-ADD")]` and
`#[reqif_coverage_demo_macros::tests("SWS-DEMO-ADD")]`. Its document has four
objects, three relations, and fifteen source locators (eight TOML declarations
and seven Rust records), with none on the generated header. Coverage objects store
`kind`; resolved relation `Source` and `Target` associations carry the links. Query
types and associations, not generated IDs.
Neither these records nor their locators prove execution or satisfaction.

`examples/coverage-demo/tests/policy.rs` loads the actual demo sources and joins
them without a header fixture (compact defaults generate one). Its read-only
policy follows relation `Type`, `Source`, and `Target` associations and requires
coverage-typed sources and requirement-typed targets. Other SpecObject project
types can pass core validation but fail this policy; missing endpoint references
fail core validation. Annotation resolution requires a declared `SpecObject` target.
CLI `check`
does not run it; run `cargo test -p reqif-coverage-demo` for the policy tests and
the actual addition test.

The XML exporter is independent of loading and consumes `&Store`. A future SQLite
exporter should use the same boundary, with policy checks before publishing output.
SQLite should write in a transaction and preserve identifiers, ownership, and provenance, so
users can perform SQL checks without changing the input pipeline. Introduce an
export trait only when both implementations reveal a useful common contract.

Lua can later be a read-only adapter over the same store/query API, with an
explicit sandbox and execution budget for untrusted checks. There is no need to
make Lua or a database responsible for loading or joining resources. Neither is
implemented in this slice.

## Checks

```sh
cargo test --workspace
cargo test -p reqif-coverage-demo
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```
