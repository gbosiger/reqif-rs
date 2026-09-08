# ReqIF TOML Parser Goal

The `reqif-toml` crate is intended to provide a human-friendly TOML authoring
format which can be converted to a ReqIF 1.2 document. The example below is a
single draft document covering the main ReqIF concepts. It describes the target
legacy TOML model. Preserve this first TOML fenced block: structural authoring
tests parse it and check ownership counts. It is not an executable document.
Compact TOML and native Rust are now the primary authoring forms; see the section
after the draft and `README.md` for current support and loading semantics.

```toml
# The ReqIF document root. `lang` is the default language for textual content.
[reqif]
lang = "en"

# Exchange-document metadata. The identifier and creation time identify the
# document itself, not one of the requirements inside it.
[reqif.header]
identifier = "DOC-001"
creation_time = "2026-07-31T12:00:00Z"
repository_id = "requirements-repository"
reqif_tool_id = "cargo-reqif2"
reqif_version = "1.2"
source_tool_id = "example-authoring-tool"
title = "Example System Requirements"
comment = "Complete ReqIF TOML design example"

# Tool extensions preserve vendor-specific content which is outside the
# standard ReqIF model. Their payload is intentionally opaque to ReqIF.
[[reqif.tool_extensions]]
name = "example-tool-view"
content = "<view name=\"All requirements\"/>"

# ---------------------------------------------------------------------------
# Datatypes
# ---------------------------------------------------------------------------

# Every datatype is identifiable and belongs to the document content.
[[reqif.content.datatypes.string]]
identifier = "DT-TITLE"
long_name = "Title"
max_length = 200

[[reqif.content.datatypes.xhtml]]
identifier = "DT-RICH-TEXT"
long_name = "Rich text"

[[reqif.content.datatypes.boolean]]
identifier = "DT-BOOLEAN"
long_name = "Boolean"

[[reqif.content.datatypes.date]]
identifier = "DT-DATE"
long_name = "Date"

[[reqif.content.datatypes.integer]]
identifier = "DT-PRIORITY"
long_name = "Priority"
min = 1
max = 5

[[reqif.content.datatypes.real]]
identifier = "DT-COVERAGE"
long_name = "Coverage"
min = 0.0
max = 100.0
accuracy = 2

# Enumeration literals are identifiable and owned by their enumeration type.
[[reqif.content.datatypes.enumeration]]
identifier = "DT-STATUS"
long_name = "Requirement status"

[[reqif.content.datatypes.enumeration.specified_values]]
identifier = "ENUM-DRAFT"
long_name = "Draft"
key = 1

[[reqif.content.datatypes.enumeration.specified_values]]
identifier = "ENUM-APPROVED"
long_name = "Approved"
key = 2

# ---------------------------------------------------------------------------
# SpecTypes and attribute definitions
# ---------------------------------------------------------------------------

# A SpecType owns attribute definitions, which reference datatypes. Objects,
# specifications, and relations carry values; relation groups do not.
[[reqif.content.spec_types.spec_object_types]]
identifier = "TYPE-REQUIREMENT"
long_name = "Requirement"

[[reqif.content.spec_types.spec_object_types.attributes]]
identifier = "ATTR-DESCRIPTION"
long_name = "Description"
datatype = "DT-RICH-TEXT"

[[reqif.content.spec_types.spec_object_types.attributes]]
identifier = "ATTR-TITLE"
long_name = "Title"
datatype = "DT-TITLE"

[[reqif.content.spec_types.spec_object_types.attributes]]
identifier = "ATTR-STATUS"
long_name = "Status"
datatype = "DT-STATUS"
multi_valued = false

[[reqif.content.spec_types.spec_object_types.attributes]]
identifier = "ATTR-PRIORITY"
long_name = "Priority"
datatype = "DT-PRIORITY"

# A specification type can also define attributes for a Specification.
[[reqif.content.spec_types.specification_types]]
identifier = "TYPE-SPECIFICATION"
long_name = "Specification metadata"

# Relations and relation groups have distinct type categories.
[[reqif.content.spec_types.spec_relation_types]]
identifier = "TYPE-TRACE"
long_name = "Trace relationship"

[[reqif.content.spec_types.relation_group_types]]
identifier = "TYPE-TRACE-GROUP"
long_name = "Traceability group"

# ---------------------------------------------------------------------------
# SpecObjects and attribute values
# ---------------------------------------------------------------------------

# SpecObjects are the identifiable requirement objects. Their values refer to
# attribute definitions through the `definition` field.
[[reqif.content.spec_objects]]
identifier = "REQ-001"
long_name = "The system shall authenticate users"
type = "TYPE-REQUIREMENT"

[[reqif.content.spec_objects.values.xhtml]]
definition = "ATTR-DESCRIPTION"
value = "<p>The system shall authenticate users before granting access.</p>"

[[reqif.content.spec_objects.values.string]]
definition = "ATTR-TITLE"
value = "User authentication"

[[reqif.content.spec_objects.values.enumeration]]
definition = "ATTR-STATUS"
values = ["ENUM-APPROVED"]

[[reqif.content.spec_objects.values.integer]]
definition = "ATTR-PRIORITY"
value = 1

[[reqif.content.spec_objects]]
identifier = "REQ-002"
long_name = "The system shall expire inactive sessions"
type = "TYPE-REQUIREMENT"

[[reqif.content.spec_objects.values.xhtml]]
definition = "ATTR-DESCRIPTION"
value = "<p>Inactive sessions shall expire after the configured timeout.</p>"

# ---------------------------------------------------------------------------
# Specifications and hierarchy
# ---------------------------------------------------------------------------

# A Specification is the root of a requirements hierarchy. Hierarchy nodes
# reference SpecObjects; they do not duplicate the requirement's content.
[[reqif.content.specifications]]
identifier = "SPEC-SYSTEM"
long_name = "System requirements"
type = "TYPE-SPECIFICATION"

[[reqif.content.specifications.hierarchy]]
identifier = "HIER-ROOT"
object = "REQ-001"

[[reqif.content.specifications.hierarchy.children]]
identifier = "HIER-SESSION"
object = "REQ-002"
is_table_internal = false

# ---------------------------------------------------------------------------
# Relations and relation groups
# ---------------------------------------------------------------------------

# A SpecRelation connects two SpecObjects and is typed by a SpecRelationType.
[[reqif.content.spec_relations]]
identifier = "REL-001"
source = "REQ-001"
target = "REQ-002"
type = "TYPE-TRACE"

# A RelationGroup groups relations between source and target specifications.
[[reqif.content.relation_groups]]
identifier = "GROUP-001"
long_name = "System traceability"
type = "TYPE-TRACE-GROUP"
source_specification = "SPEC-SYSTEM"
target_specification = "SPEC-SYSTEM"
spec_relations = ["REL-001"]
```

## Primary Authoring

Use compact TOML for shared types/configuration and native Rust for declarations
beside code. A complete compact document can be written as:

```toml
[reqif]
datatype = [{id = "DT-TEXT", kind = "string"}]
attribute-definition = [{id = "AD-TEXT", key = "text", datatype = "DT-TEXT"}]
spec-object-type = [{id = "SOT-REQ", attributes = ["AD-TEXT"]}]
spec-object = [{id = "REQ-001", type = "SOT-REQ", values = {text = "Users shall be able to log in."}}]
specification = [{id = "SPEC", children = ["REQ-001"]}]
```

`[[reqif.datatype]]` and the other compact arrays of tables are equivalent.
Each attribute definition has exactly one owning type through `attributes`,
even across resources. Do not clone a definition into multiple types. Its `key`
must be unique within the type; unknown `values` keys and unknown declaration or
configuration fields are errors. Do not infer ownership from declaration order.
Specification `children` generates hierarchy IDs deterministically from the
specification ID, child index, and object ID. Omitted specification `type` generates
the empty `REQIF-SPECIFICATION-TYPE`. A `reqif.spec-relation` requires `id`, `type`,
`source`, and `target`; define its `reqif.spec-relation-type` explicitly. `refines`
is not a magic built-in relation type.

Alternatively remove the TOML object entry and load this Rust with its shared types:

```rust
#[reqif_macros::reqif_spec(
    id = "REQ-001", type = "SOT-REQ",
    values(text = "Users shall be able to log in.")
)]
fn login() {}
```

Generic attributes return the existing application item unchanged. No requirement
constants, generated structs, runtime code, or application dependency on `reqif-core`
are required; depend on `reqif-macros` under that name. Compilation validates literal
syntax, not the ReqIF model, profiles, references, or satisfaction. A generic
`#[reqif_macros::reqif_relation(id = "REL", type = "SRT", source = "A", target = "B")]`
requires explicitly declared endpoint objects and a declared relation type at join.

No macro is required for a direct documented declaration: one exact Rustdoc
`reqif-spec` or `reqif-relation` fenced block on a supported ordinary item or impl
method declares that item. Its body uses TOML fields (`id = "REQ-001"`, `type = ...`,
`values = { text = "..." }`); relation fences also use `source` and `target`.
Ignore other fences and docs, fields, trait methods, and opaque macro templates.
Do not combine a documentation fence with `reqif_spec` or `reqif_relation` on one item.
ReqIF fences may sit inside Rustdoc HTML comments: static collection still sees the
source fence while rendered documentation hides it. Add concise declaration and
endpoint IDs as ordinary documentation after the comment when readers need a lookup
key; no documentation aggregation macro or generated requirements module is used.

Traces use `#[reqif_macros::trace(profile = "implementation", target = "REQ-001")]`.
With a declared `SOT-COVERAGE` owning string key `kind` and declared relation type
`SRT-IMPLEMENTS`, configure:

```toml
[reqif.annotations.implementation]
macros = ["implements", "project_macros::implements"]
type = "SOT-COVERAGE"
relation_type = "SRT-IMPLEMENTS"
values = {kind = "implementation"}
```

`type` selects the generated ordinary object type. `relation_type` selects a
generated typed relation with `Source` pointing to that object and `Target` to
the declared target `SpecObject`. Optional `values` supplies object native scalars;
optional `relation_values` supplies relation native scalars through owned keys and
requires `relation_type`. Optional legacy `target` and `evidence` select distinct
object string keys for target ID and source-path/item evidence; without
`relation_type`, both keys are required and only an object is generated. Validate
even unused profiles. Unknown fields, wrong types/keys/values, and duplicate macro
registrations fail. Generated annotation objects cannot become annotation targets.
See root `README.md` for a complete usable shared-definition and trace example.

The collector reserves bare `reqif_spec`, `reqif_relation`, and `trace`, and exact
`reqif_macros::` paths with optional leading `::`. There are no `spec_object` or
`spec_relation` attribute aliases; TOML role keys are unchanged. Project `macros` entries match
exact paths or explicitly registered bare names; list paths without leading `::`.
Collect all attributes at supported sites as pending candidates, ignoring
unregistered candidates including their argument-parse errors at join. Reserved
generic syntax errors fail immediately. Do not expand arbitrary macros or resolve
imports, aliases, reexports, or shadowing. Ordinary item attributes and impl methods
are sites, not fields, variants, parameters, expressions, trait methods, foreign
items inside extern blocks, or associated const/type attributes. See `compact.rs`
and `crates/reqif-rust/README.md` for the exact item boundary. Native values are
unsuffixed strings, booleans, `i64` integers, finite `f64` numbers, maps, and arrays,
not calls or interpolation. Attribute fields use equals and nested parentheses;
braced maps use colons. Generic declarations do not register application symbols.

`reqif!` / `reqif_core::Requirement` consts and library `reqif_macros::implements`
and `reqif_macros::tests` are deprecated compatibility, not primary (no Rust
deprecation warnings). The expression macro needs a const initializer at module
scope, never a standalone invocation. Bare `reqif!` remains reserved. Exact library
annotation paths retain legacy behavior; bare `implements`/`tests` first use project
registrations, then fall back to same-named profiles, otherwise they are ignored.
Only direct item-const initializers register names prefixed by inline modules.
Bare annotation symbols are module-relative; multi-segment paths are exact names
with leading `::` removed. There is no parent lookup or interpretation of `crate`,
`self`, or `super`. Function-local constants use module prefixes, not block scope;
duplicate symbols across files fail. Parenthesized/block initializers, associated
constants, and other expression placements are collected without symbols.

Direct generic objects/relations and generated trace objects/relations receive
`AlternativeId` locators `reqif-source:<percent-encoded-path>#Lline:Ccolumn` at the
original attribute start, with one-based lines and Unicode-character columns.
Only URI-unreserved path bytes and `/` remain literal. An explicit `alternative_id`
on a direct declaration wins the one model slot. External identifiers are not
globally indexed by `find`, need not be globally unique, and survive XML exchange.
Library callers control locator paths through their loaded source names. For
`cargo req` metadata discovery, paths under the workspace root are
workspace-relative; explicit `--input` paths under the current directory are
current-directory-relative. Paths outside those roots remain unchanged, so do
not promise cross-checkout portability. Standalone TOML `load`/`TomlLoader` also adds automatic
locators to all model-applicable compact and legacy authored declarations at their
actual original spans; explicit alternative IDs win. Root, content, header, and
attribute-value nodes receive none. Public TOML `emit`/`emit_at` do not inject
provenance because extracted buffers lack original source lines. Raw Rust TOML
compatibility markers/wrappers use emission only and receive no automatic locators;
legacy `reqif!` declarations also receive none.

Generated object `C_<uuid>`, relation `R_<uuid>`, and hierarchy `H_<uuid>` IDs are
38-character UUIDv5-based identifiers, not huge reversible UTF-8 hex encodings.
Hash the fixed `cargo-reqif2 generated identity` domain, prefix, and components
with u64 big-endian UTF-8 byte lengths in the fixed UUID URL namespace. Trace
components are profile, source-path/item evidence, and target; hierarchy components
are specification ID, child index, and object ID. Source line/column changes affect
locators, not generated identity; trace IDs remain caller-source-path dependent.
Previously exported experimental generated IDs change with this algorithm.

Compact defaults are deterministic: omitted `last_change` and generated header
`creation_time` use `1970-01-01T00:00:00Z`, never the current time.
`[reqif.defaults]` accepts only `last_change`, `creation_time`, `identifier`,
`title`, and `max_length`. Dates must be RFC3339 strings or TOML datetime literals.
`identifier`/`title` customize the generated header, not declarations. If no
resource supplies an explicit header, a compact batch generates one with ID
`DOC-REQIF`, title `Requirements`, version `1.2`, and tool/source tool `cargo-reqif2`.
An explicit header suppresses generation; multiple explicit headers fail. Equal
defaults merge across resources; conflicts fail, and explicit declaration fields
win. Compact defaults do not fill missing required fields in legacy input.

Omitted string length defaults to `i64::MAX` unless `max_length` is configured.
Integer bounds default to `i64::MIN`/`i64::MAX`; real bounds to
`-f64::MAX`/`f64::MAX`, and accuracy to 16. Set numeric constraints on datatypes,
not in defaults. Native value families follow the resolved definition/datatype,
not literal shape: dates use RFC3339 strings (or TOML datetime literals), booleans
and numbers use native scalars, and integer literals can supply real values.
XHTML strings normalize to namespace-qualified XHTML content with conservative
validation, not full XSD validation or an arbitrary XML/browser-sanitizer guarantee.
Malformed/unsupported markup, foreign namespaces, DTDs, and processing instructions
are rejected. A markup-looking string remains text for a string datatype.

The validated profile includes primitive string/boolean/integer/real/date/XHTML
datatypes and definitions/values, objects, specifications/hierarchy, relations,
and their types, including relation-group types. Enumeration, relation-group
instances, and tool-extension payloads remain unsupported.

## Model and Compatibility

`reqif-core::model` is the sole structural authority. The TOML adapter walks a
generic span-preserving `toml_edit` syntax tree; it must not introduce ReqIF-shaped
DTOs or a second structural schema. `reqif-toml/src/bindings.rs` supplies authoring
spellings/aliases and family discriminators only. Const checks verify family
subclasses, effective containment slots, and inferred definition containment;
scalar types, required properties, cardinalities, and association shape come from
the core model. Compact TOML and native Rust retain generic spanned syntax in
`reqif-core::authoring`, not ReqIF-shaped DTOs or a duplicate structural schema.
At join the resolver works across the whole resource batch, resolves defaults,
ownership, keys, symbols, and profiles, and emits the same model events. Native
Rust tokens are not converted through TOML.

Adapters emit `BeginNode`, `Attribute`, `Reference`, `Payload`, and `EndNode`
operations through `EventSink`. `ResourceBuilder` consumes borrowed events
immediately into owned local arena records, not a retained event log. Records
contain generic attributes, children, references, payloads, parent handles, and
provenance. A failed emit poisons the builder; `finish` cannot return partial
success. The TOML adapter exposes `emit` and `emit_at` separately from `load`, so
syntax emission to a recording sink is not evidence of instance validity.

Nested untagged definitions emit builder-only `NodeClass::AttributeDefinition`.
At join, the referenced datatype selects a concrete definition class using the
model's `Type` association, even across resources. Join rechecks its concrete
shape and targets before exposing a validated node. Do not add a parallel
datatype-to-definition mapping in an adapter.

The builder and join use inherited model metadata for structural checks.
`Store::join` additionally validates identifiers, references, timestamps, attribute
ownership, duplicate values, string and numeric constraints, and XHTML for the
supported subset.
Reference resolution consults concrete-kind association metadata, not three
dedicated const schema edges. Other families still require semantic validation
before enabling them at join; structural emission alone does not enable support.

Legacy containment must be expressed through nested TOML tables, not declaration-order
conventions between sibling arrays. Compact ownership uses explicit `attributes`
references instead. `crates/reqif-toml/tests/authoring.rs` parses
this example as generic TOML and checks enumeration-literal and
attribute-definition ownership. It does not load the draft into a validated store.

The static schema in `reqif-core` is checked at compile time. Its marker types
and const `SchemaEdge` declarations check class/role compatibility, not the
contents of user-authored documents. Identifier resolution, occurrence counts,
datatype bounds, and other instance constraints still require runtime validation.
Legacy structural input requires explicit `last_change` and header
`creation_time` as RFC3339 strings. This larger draft omits timestamps and is not
accepted by the production loader. Enumeration `other_content` defaults remain
undecided. `reqif-xml` maps authored/model version `1.2` to XML header version `1.0`
on export and back on import.

Raw TOML markers and wrappers are retained compatibility, not primary ergonomics.
`reqif-macros` also supplies syntax-only Rust markers. The direct
`reqif_macros::requirements!` accepts exactly one unsuffixed raw string literal,
an optional trailing comma, and any macro delimiter, then expands to nothing.
Compilation does not validate TOML or prove domain correctness; use the loader
and `Store::join`. The Rust collector recognizes that exact qualified path and
the retained `reqif_core::requirements!`, optionally prefixed by `::`, not aliases.

`#[reqif_macros::wrapper(covers)]` on a `macro_rules!` definition registers the
static envelope `name! { covers = RAW_STRING; ITEMS... }`. The literal is a TOML
fragment, not shorthand coverage IDs; `covers = ["REQ-001"]` is not supported.
The attribute takes one identifier naming the envelope field, checks that the
item is a macro definition, and returns it unchanged without inspecting rules.
The macro author must implement this grammar and may forward or discard the
literal. The collector accepts zero or more trailing Rust items and visits them
recursively, including function bodies.

Registrations are unique and file-wide, not lexical scope resolution. Definitions
must be in the parsed file outside macro bodies; only unqualified wrapper calls
are recognized. Do not resolve aliases, imports, or shadowing. Duplicate
registrations are errors. Macro templates and unregistered opaque bodies are not
scanned, macro expansion is not run, and modules and `include!` are not resolved.
Collect all parsed `cfg` branches, including disabled branches and `#[cfg(test)]`.

`examples/coverage-demo` uses documented `#[reqif_macros::spec(...)]` and
`#[reqif_macros::relation(...)]` attributes on its public `addition` module, a
software-level `spec` on `Adder`, and project
`#[reqif_coverage_demo_macros::implements("SWS-DEMO-ADD")]` and
`#[reqif_coverage_demo_macros::tests("SWS-DEMO-ADD")]` attributes.
These proc macros live in `examples/coverage-demo/macros`, accept one string ID,
and forward the unchanged item to generic `trace` with `demo-implements` or
`demo-tests`. The project `tests` macro does not add `#[test]`. TOML registers
both bare names and exact `reqif_coverage_demo_macros::` paths; no expansion or
import resolution is used during collection. The macro package does not opt into
source scanning. The demo has four objects, three typed relations, and seven source
Rust locators: two requirements, one direct relation, and two generated object/relation
pairs. Eight standalone TOML declaration locators bring the total to fifteen, at actual source
spans; the generated header has none. Its
standalone load generates a header without a fixture; the demo explicitly sets
date defaults to `2026-09-08T00:00:00Z`. Query types and associations, not fixed
generated IDs. `TYPE-DEMO-COVERAGE` owns only `kind`; relation `Source` and `Target`
associations carry links. The custom policy in `tests/policy.rs` follows resolved
relation `Type`, `Source`, and `Target`, requiring coverage-typed sources and
requirement-typed targets. Other project object types can pass core but fail policy;
missing endpoint references fail core. Evidence proves neither execution nor
requirement satisfaction. CLI `check` does not run
the policy; run `cargo test -p reqif-coverage-demo` for it and the addition test.
See `examples/coverage-demo/README.md` for the example's loading boundary.

`reqif-xml` provides `XmlLoader`, `load`, and `emit` plus
`write(&Store, impl Write)`. Its namespace-aware XML frontend emits the same core
events with original UTF-8 byte positions; DTDs are disabled. It is an adapter,
not a second structural schema, and loading still requires `Store::join`.
XML exchange supports the validated primitive/XHTML profile, specifications/hierarchy,
relations, supported defaults, and alternative IDs, not full ReqIF. Enumeration,
relation-group instances, and tool-extension payloads remain unsupported. XHTML
normalization and conservative checks are not full XSD validation.
The writer preflights supported nodes, attributes, associations,
payloads, and XML 1.0 characters before emitting escaped UTF-8 XML. It does not
flush, and I/O failures can leave partial output. Neither CLI command runs XSD
validation or an external XML verifier; do not equate core validation or export
with full ReqIF conformance.

XML uses an `ALTERNATIVE-ID` association wrapper containing an `ALTERNATIVE-ID`
record with `IDENTIFIER`, as required by the standard; repeated tag names do not
mean multiple alternative IDs on one owner. Exported relation `SOURCE`/`TARGET`
references name actual object identifiers and are validated links despite opaque
generated IDs. The tooling requirements' `verification` strings remain text, not
resolved native links.

The Clap-based `cargo-req` CLI loads `.toml`, `.rs`, `.reqif`, and `.xml` resources
through the sibling loaders and `load_resources`, then validates with `Store::join`.
From the workspace root, run:

```sh
cargo run -p cargo-req -- --package reqif-coverage-demo check
cargo run -p cargo-req -- --package reqif-coverage-demo export --format xml --output target/coverage-demo.reqif
cargo install --path crates/cargo-req
cargo req --package reqif-coverage-demo check
cargo req --package reqif-coverage-demo export --format xml --output target/coverage-demo.reqif
```

Without explicit inputs, `cargo metadata --no-deps` selects package document roots.
`[package.metadata.req]` accepts `root`, `files`, `sources`, and ordered `includes`.
A selected root loads its files/sources, then each explicitly included workspace
package's files/sources. The ReqIF header is ordinary authored input and the
assembled document must contain exactly one; included packages are headerless
fragments. Includes use exact workspace package names; missing, duplicate, and
cyclic includes fail. Cargo dependencies are never requirement dependencies.
`--package` selects one or more roots; `--workspace` validates every `root = true`
package independently. Multiple marked roots require one of those selectors. If no
root is marked, legacy workspace aggregate discovery remains available.
Rust source scanning is opt-in: package `sources = true` enables that member
(including a root package); workspace `sources = true` enables all members.
Package `sources = false` does not override workspace enablement. Without either
flag, load configured files only. A `req` table may omit `files` only with
`sources = true`.

For enabled members, recursively scan physical `.rs` files under `src`, `tests`,
`examples`, and `benches`, and add Cargo target `.rs` entry files except build
scripts. Missing standard directories are allowed. Do not scan custom target
parents or siblings or traverse `target`, `.git`, or symlink directories.
Symlink files participate in canonical deduplication. Sort discovered paths
lexically and append them after all configured workspace/member files.
Marker-free files count as resources and must parse as Rust. This is not module
resolution: unreferenced files and all parsed `cfg` branches participate; build
scripts and macros are not executed. Do not follow `include!`, generated sources,
or `#[path]` modules. Outside modules must be listed in `files` unless they are
Cargo target entry files. TOML remains explicit, not automatically scanned.

`--manifest-path` selects the discovery manifest; otherwise Cargo searches from
the current directory. Repeatable `--input FILE` overrides metadata and scanning entirely,
uses current-directory-relative paths, and preserves argument order. Malformed
metadata, empty discovery, inaccessible files, and unknown extensions are errors.
Options work before or after the subcommand, including repeated `--input` across
it. `--jobs` must be nonzero and defaults to available parallelism. Stdin input
is not supported; `--input -` is not a stdin selector.

The coverage demo root loads `document.toml`, its requirements TOML, scanned
`src/lib.rs`, and marker-free `tests/policy.rs`; it has five `SpecObject`s and 44
nodes. The generic demo root loads its document header, requirements TOML, and
scanned source; it has two `SpecObject`s. The CLI's "requirement object(s)" count
includes all `SpecObject`s.

`check` prints resource/object/node counts after validation, not project-specific
policy results. `export` defaults to XML on stdout (`--output -`); diagnostics go
to stderr. File export writes and flushes a temporary file in the existing output
parent directory before atomic persistence, preserving existing output on
validation or serialization failure. Reject canonical output paths aliasing inputs,
including symlinks. This guard is not a general hard-link identity check, protection
against concurrent filesystem changes, or a crash-durability guarantee.
See `crates/cargo-req/README.md` for CLI examples.

Resources loaded in one batch are fragments of one document. Bounded scoped
workers produce owned `ResourceStore` arenas with symbolic references, without
mutating a shared store. Join remaps local `NodeId`s, merges root/content shells
into canonical document nodes, and indexes declarations before inference and
reference resolution. It never exposes a partial validated `Store`.
Exactly one header is required after compact header generation. Maintain deterministic caller
resource order and retain original source byte positions, including when TOML is
embedded in Rust. Scalar properties and reference strings retain fine-grained
value spans, including individual reference-array entries; node/table spans are
used for missing properties. `emit_at` shifts events through `OffsetSink` and
forwards sink diagnostics without shifting them twice. The Rust loader sends all
extracted TOML fragments into one builder retaining the original Rust source.

Use the read-only generic query API: `of_kind` selects an exact concrete kind,
`find` returns an identifier's handle, `node` retrieves its record, `reference`
follows a resolved role, and `string` reads a textual scalar. Traverse containment
through `children`; handles are arena-local. See `README.md` for a query example.
Keep custom checks and output adapters separate from loading. SQL/SQLite and Lua
adapters remain deferred. Measure concurrency and memory
costs before adding interning or alternative storage; bounded workers do not bound
total document memory. Compact resolution retains syntax and clones owned
sources/values during lowering; do not promise zero-copy or bounded-memory
performance without measurements.
