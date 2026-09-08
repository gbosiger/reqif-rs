# Coverage Demo

Compact TOML owns the project types and mappings; the project's small
[`reqif-coverage-demo-macros`](macros/src/lib.rs) crate owns its `specifies`,
`implements`, and `tests` vocabulary. No requirement constants, generated
application structs, embedded TOML, or ReqIF type names in Rust are needed.

```rust
#[specifies(
    id = "SWS-DEMO-USER-ADD",
    values(text = "The crate shall provide users with addition of two u32 operands.")
)]
pub mod addition {
    #[specifies(
        id = "SWRS-DEMO-ADD",
        values(text = "Adder shall return the sum of two u32 operands as a u64 without overflow."),
        refines = "SWS-DEMO-USER-ADD"
    )]
    pub struct Adder;

    impl Adder {
        #[specifies(
            id = "SWRS-DEMO-RETURN",
            values(text = "Adder shall preserve the full u32 addition result in its u64 return value."),
            refines = "SWS-DEMO-USER-ADD"
        )]
        #[implements("SWRS-DEMO-ADD")]
        pub fn add(left: u32, right: u32) -> u64 {
            u64::from(left) + u64::from(right)
        }
    }

    #[cfg(test)]
    #[tests("SWRS-DEMO-ADD", "SWRS-DEMO-RETURN")]
    fn adds_without_overflow() {
        assert_eq!(Adder::add(u32::MAX, u32::MAX), 8_589_934_590);
    }
}

pub use addition::Adder;
```

The root re-export preserves the ergonomic `reqif_coverage_demo::Adder` API without
acting as a synthetic requirement host. `tests` adds Rust's `#[test]` attribute;
one multi-target test annotation creates one evidence object and a typed relation
to every listed requirement.

## Project Configuration

[`requirements.toml`](requirements.toml) declares a shared string datatype and
two attribute definitions: the requirement type owns `text`, and the coverage
type owns `kind`. It also declares ordinary relation types
`TYPE-DEMO-IMPLEMENTS`, `TYPE-DEMO-TESTS`, and `TYPE-DEMO-REFINES`.

```toml
[reqif.declarations.specifies]
macros = ["specifies", "reqif_coverage_demo_macros::specifies"]
kind = "spec-object"
object_type = "TYPE-DEMO-REQUIREMENT"
relations = {refines = "TYPE-DEMO-REFINES"}

[reqif.annotations.demo-implements]
macros = ["implements", "reqif_coverage_demo_macros::implements"]
type = "TYPE-DEMO-COVERAGE"
relation_type = "TYPE-DEMO-IMPLEMENTS"
values = {kind = "implementation"}

[reqif.annotations.demo-tests]
macros = ["tests", "reqif_coverage_demo_macros::tests"]
type = "TYPE-DEMO-COVERAGE"
relation_type = "TYPE-DEMO-TESTS"
values = {kind = "test"}
```

The project macros validate only their local syntax and preserve their annotated
items. The static collector matches their configured paths without expanding them;
ReqIF type names and relationship mappings live in TOML, not macro code.

The static collector does not expand procedural macros. The profile's `macros`
list explicitly registers bare and qualified project attribute spellings. It
does not resolve imports or aliases. Generic declarations use
`reqif_macros::spec_object(...)` and `reqif_macros::spec_relation(...)`; generic
traces use `reqif_macros::trace(profile = "...", target = "...")`. Requirement
types and implementation/test semantics are project-owned, not built-ins.

Joining the standalone demo produces five `SpecObject`s and five `SpecRelation`s:
three project requirements, two generated evidence objects, two configured refines
relations, one implementation relation, and two test relations. Coverage objects store only their kind;
resolved `Source` and `Target` associations carry the links, not string keys.
Query types and associations rather than hard-coding generated identifiers.
Standalone CLI loading reports two resources and 44 nodes, including source
alternative IDs; workspace totals depend on the other configured resources.

The collector/core automatically adds an `AlternativeId` to configured project
requirements and relations, and to generated evidence objects and relations.
Standalone TOML loading adds eight more, for eighteen locators total (eight TOML
and ten Rust).
Each is a `reqif-source:<percent-encoded-path>#Lline:Ccolumn` locator at the actual
original declaration span, with one-based lines and Unicode-character columns.
Only URI-unreserved path bytes and `/` remain literal; an explicit alternative ID
wins. With `cargo req`, metadata-discovered paths are workspace-relative and
explicit paths under the current directory are current-directory-relative; other
caller paths remain unchanged and are not portable across checkouts.
XML export/import preserves all eighteen locators. The generated header has none;
root, content, and attribute-value nodes also receive none. Raw Rust TOML
compatibility markers use emission only, without automatic locators, unlike
standalone compact and legacy TOML loading.
Shared date defaults remain `2026-09-08T00:00:00Z`; standalone loading generates
a header, while an explicit workspace header takes precedence.

Generated evidence and relation IDs use `C_<uuid>` and `R_<uuid>` (38 characters),
not huge reversible UTF-8 hex strings. The UUIDv5 length-delimited hashing uses
the fixed URL namespace and `cargo-reqif2 generated identity` domain, as described
in the [root README](../../README.md#source-locators); hierarchy IDs use `H_<uuid>`.
Previously exported experimental IDs change. Trace identity remains dependent on
caller source path/item, profile, and target, but not line or column.
Opaque exported `SOURCE`/`TARGET` references still name actual object identifiers
and are validated links. Repeated XML `ALTERNATIVE-ID` tags are the standard
association wrapper containing its same-named record, not duplicate IDs on an owner.

## Validation Boundary

Compilation checks syntax, not the ReqIF model, profile configuration, or
requirement satisfaction. `#[tests]` does not add `#[test]`. The collector includes
all parsed `cfg` branches, including disabled tests, without executing them.
Loading and `Store::join` resolve types, keys, profiles, and endpoint references.

[`tests/policy.rs`](tests/policy.rs) follows resolved relation `Type`, `Source`,
and `Target` associations. Project policy requires coverage-typed sources and
requirement-typed targets; the refines relation is deliberately outside that
coverage policy. Core accepts other SpecObject project types, so the
negative policy tests manually author such relations. Missing target references
instead fail core validation. Recorded evidence proves neither test execution
nor satisfaction. Tests also verify actual attribute locations and XML round-trip.

## Run

From the workspace root:

```sh
cargo test -p reqif-coverage-demo-macros -p reqif-coverage-demo
cargo run -p cargo-req -- --package reqif-coverage-demo check
```

The package's ordered files list loads `document.toml` first; its header remains
ordinary ReqIF content. CLI `check` does not run custom policy or the addition test. The macro package tests
that application items remain usable, including method signatures and test-evidence
annotations that add `#[test]`.

`[package.metadata.req]` enables scanning for the demo and explicitly lists
`document.toml` and `requirements.toml`. Discovery includes marker-free `tests/policy.rs`; the separate
macro package does not opt into scanning. Scanning does not expand macros, resolve
modules, or follow `include!`. `--package reqif-coverage-demo` selects this root;
`--input` bypasses metadata discovery entirely.
