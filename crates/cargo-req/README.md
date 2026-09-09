# cargo-req

Validate project requirements and export the merged document as ReqIF XML.

```sh
cargo req check --manifest-path Cargo.toml --jobs 4
cargo req export --format xml --output requirements.reqif
cargo req --input requirements/project.toml export --input src/lib.rs
cargo-req check --input requirements.reqif
```

`--manifest-path`, `--jobs`, `--input`, `--package`/`-p`, `--workspace`, `--format`, and `--output` work before
or after the subcommand. `--input FILE` is repeatable, including across the
subcommand, and overrides metadata discovery entirely. `--package` is repeatable;
`--workspace` is a root-selection mode, and both are incompatible with
`--input`. Explicit paths are
relative to the current working directory. `--jobs` must be nonzero; its default
is the available parallelism. Export defaults to XML on stdout; `--output -`
explicitly selects stdout. Diagnostics go to stderr.

Without explicit inputs, discovery runs `cargo metadata --no-deps` using the
supplied manifest (or Cargo's normal current-directory search):

```toml
[workspace.metadata.req]
files = ["requirements/project.toml"]

# In a workspace member's manifest:
[package.metadata.req]
root = true
sources = true
# Optional additional resources, including modules outside standard directories:
files = ["requirements/document.toml", "requirements/extra.toml", "custom/modules/extra.rs"]
# Exact workspace package names containing reusable document fragments:
includes = ["shared-requirements"]
```

Packages with `root = true` are independent ReqIF documents. A selected root
loads its ordered files and sources, followed by included packages in `includes`
order. The ReqIF header is ordinary authored content, conventionally in the first
file; the assembled document must contain exactly one. Included packages are
fragments and must not contribute another header. Includes only name workspace
members; Cargo dependencies are never traversed. Missing, duplicate, and cyclic
includes are errors. `--package NAME` selects one or more roots regardless of `root`;
`--workspace` selects every marked root. If multiple roots are marked, default
discovery requires one of those selectors. If none are marked, the CLI preserves
the legacy aggregate workspace document: workspace files precede member files,
and members are sorted by manifest path. Each `files` array retains its order.
Canonical file paths are deduplicated in first-seen order.
Rust source discovery is opt-in: `sources = true` in package metadata enables
that member (including a workspace-root package); in workspace metadata it enables
all workspace members. Package `sources = false` does not override workspace
enablement. Without either flag, only configured files are loaded. `files` may
be omitted when `sources = true`; otherwise a `req` table requires `files`.

For enabled members, discovery recursively scans physical `.rs` files under
`src`, `tests`, `examples`, and `benches`, and adds each Cargo target's `.rs`
entry file (lib/bin/test/example/bench, excluding build-script targets). It does
not scan a custom target's parent or siblings. Missing standard directories are
allowed. Directories named `target` or `.git` and symlink directories are not
traversed; symlink files participate in canonical deduplication. Discovered paths
are sorted lexically and appended after **all** configured workspace/member files.
Files without requirement markers still count as resources and must parse as Rust.

This is a physical scan, not Rust module resolution: even unreferenced files and
disabled `cfg` branches are parsed. No build scripts or macros are executed, and
`include!`, generated sources, and `#[path]` modules are not followed. Files in
standard directories are scanned regardless of how they are referenced; modules
elsewhere must be listed in `metadata.req.files` unless they are target entry
files. Keep fixture sources outside scanned directories if they should not be
loaded. TOML is still explicit via `files`; manifests and unrelated TOML are never
automatically treated as ReqIF. `--input` bypasses both metadata and scanning.

Malformed metadata, empty discovery, inaccessible files, and unknown extensions
are errors. Supported extensions are `.toml`, `.rs`, `.reqif`, and `.xml`.

The CLI uses the sibling adapters' `TomlLoader`, `RustLoader`, and `XmlLoader`
through `reqif_core::loader::load_resources`, then validates the complete batch
with `Store::join`. Export calls `reqif_xml::write(&Store, impl Write)` only after
validation. File output is written and flushed to a temporary file in the same
parent directory before atomic persistence. Existing output is preserved on
validation or serialization failure. For multiple roots, export requires an
existing output directory and writes `<package>.reqif` per root; stdout is
rejected. Canonical output paths that alias an input,
including symlinks, are rejected. This is not a crash-durability guarantee or
protection against concurrent filesystem changes.

The CLI's "requirement object(s)" includes implementation/test records, not just
requirements.
`check` does not run project-specific policy or tests.

Standalone compact and legacy TOML loading adds `AlternativeId` locators to every
model-applicable authored declaration; explicit alternative IDs win. Generic Rust
`reqif_spec`/`reqif_relation` attributes and traces also receive locators. Root,
content, header, and attribute-value nodes do not. Public TOML `emit`/`emit_at` and
raw Rust TOML compatibility markers do not automatically inject provenance.
Locators use `reqif-source:<percent-encoded-path>#Lline:Ccolumn` at original spans,
with one-based lines and Unicode-character columns. Only URI-unreserved path bytes
and `/` remain literal. Metadata-discovered paths below the workspace root are
workspace-relative; explicit `--input` paths below the current directory are
current-directory-relative. Paths outside those roots remain unchanged, so
locators are not guaranteed portable across checkouts.

Default generated `C_<uuid>`, `R_<uuid>`, and `H_<uuid>` identifiers are
38-character UUIDv5 hashes; annotation profiles may configure a readable object
`id_prefix`. See the
[identity algorithm](../../README.md#source-locators) for fixed namespace/domain
and length-delimited components. Trace IDs depend on caller source path, not line
positions. Exported relation endpoints reference actual objects despite opaque IDs.
XML's repeated `ALTERNATIVE-ID` tag is the standard association wrapper containing
its same-named record, not multiple alternative IDs on one owner. Neither command
runs XSD validation or an external XML verifier.

After workspace registration, run the subprocess integration tests with:

```sh
cargo test -p cargo-req
```

The self-project test selects the generic and coverage demo roots explicitly.
