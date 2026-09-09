# Coverage Demo

Rustdoc fences declare requirements beside application items. Compact TOML owns
the project types and trace mappings; the project's small
[`reqif-coverage-demo-macros`](macros/src/lib.rs) crate owns only its `implements`
and `tests` vocabulary. No requirement constants or generated application structs
are needed.

```rust
/// ```reqif-spec
/// id = "SWS-DEMO-USER-ADD"
/// type = "TYPE-DEMO-REQUIREMENT"
/// values = { text = "The crate shall provide users with addition of two u32 operands." }
/// ```
pub mod addition {
    /// ```reqif-spec
    /// id = "SWRS-DEMO-ADD"
    /// type = "TYPE-DEMO-REQUIREMENT"
    /// values = { text = "Adder shall return the sum of two u32 operands as a u64 without overflow." }
    /// ```
    pub struct Adder;

    impl Adder {
        /// ```reqif-spec
        /// id = "SWRS-DEMO-RETURN"
        /// type = "TYPE-DEMO-REQUIREMENT"
        /// values = { text = "Adder shall preserve the full u32 addition result in its u64 return value." }
        /// ```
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

The root re-export preserves the ergonomic `reqif_coverage_demo::Adder` API.
`implements` creates implementation object `IMPL-FN-ADD` and a typed relation to
`SWRS-DEMO-ADD`. `tests` adds Rust's `#[test]`, creates test object
`TST-ADDS_WITHOUT_OVERFLOW`, and creates a typed relation to each listed requirement.

## Project Configuration

[`requirements.toml`](requirements.toml) declares a requirement type owning `text`,
separate implementation and test object types, and the implements/tests relation
types.

```toml
[reqif.annotations.demo-implements]
macros = ["implements", "reqif_coverage_demo_macros::implements"]
type = "TYPE-DEMO-IMPLEMENTATION"
relation_type = "TYPE-DEMO-IMPLEMENTS"
id_prefix = "IMPL-FN"

[reqif.annotations.demo-tests]
macros = ["tests", "reqif_coverage_demo_macros::tests"]
type = "TYPE-DEMO-TEST"
relation_type = "TYPE-DEMO-TESTS"
id_prefix = "TST"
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

Joining the demo produces five `SpecObject`s and three `SpecRelation`s: three
documented requirements, one implementation object, one test object, one
implementation relation, and two test relations. Resolved `Source` and `Target`
associations carry the links. Package loading reports four resources and 36 nodes.

The collector/core automatically adds an `AlternativeId` to configured project
requirements and to generated implementation/test objects and relations. The demo
contains fifteen locators total (seven TOML and eight Rust).
Each is a `reqif-source:<percent-encoded-path>#Lline:Ccolumn` locator at the actual
original declaration span, with one-based lines and Unicode-character columns.
Only URI-unreserved path bytes and `/` remain literal; an explicit alternative ID
wins. With `cargo req`, metadata-discovered paths are workspace-relative and
explicit paths under the current directory are current-directory-relative; other
caller paths remain unchanged and are not portable across checkouts.
XML export/import preserves all fifteen locators. The header has none;
root, content, and attribute-value nodes also receive none. Raw Rust TOML
compatibility markers use emission only, without automatic locators, unlike
standalone compact and legacy TOML loading.
Shared date defaults remain `2026-09-08T00:00:00Z`; standalone loading generates
a header, while an explicit workspace header takes precedence.

`id_prefix` derives readable object IDs from the final Rust item name, uppercasing
it while preserving underscores. Generated relation IDs remain `R_<uuid>` values.
Opaque exported `SOURCE`/`TARGET` references still name actual object identifiers
and are validated links. Repeated XML `ALTERNATIVE-ID` tags are the standard
association wrapper containing its same-named record, not duplicate IDs on an owner.

## Validation Boundary

Compilation checks syntax, not the ReqIF model, profile configuration, or
requirement satisfaction. `#[tests]` adds `#[test]`. The collector includes
all parsed `cfg` branches, including disabled tests, without executing them.
Loading and `Store::join` resolve types, keys, profiles, and endpoint references.

[`tests/policy.rs`](tests/policy.rs) follows resolved relation `Type`, `Source`,
and `Target` associations. Project policy requires the corresponding implementation
or test source type and requirement-typed targets. Core accepts other SpecObject
project types, so the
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
