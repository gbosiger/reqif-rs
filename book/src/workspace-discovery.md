# Workspace Discovery

Without `--input`, `cargo req` reads Cargo metadata:

```toml
[package.metadata.req]
root = true
files = ["requirements/document.toml", "requirements.yaml", "design.md"]
sources = true
includes = ["shared-requirements"]
policies = ["requirements/policy.lua"]
source-hierarchy = true
```

`files` are relative to the package manifest and retain their order. Supported
authoring files include TOML, YAML, Markdown, and Rust. The ReqIF header is ordinary
authored content, conventionally in the first file. A complete document must
contain exactly one header after compact defaults are resolved.

`includes` names workspace packages containing headerless fragments. Includes are
ordered, explicit, and independent of Cargo dependencies. Missing, duplicate, and
cyclic includes are errors.

`policies` lists Lua script paths, `{ script, data }` entries that pair a script
with a JSON file, or `{ rules }` entries that name a [declarative policy](reference/policies.md).
Paths are relative to the owning manifest. Workspace
policies run first, followed by root and explicitly included package policies in
resource order. They are executed only after every selected document has joined
successfully. Policy files and script data do not count as requirement
resources. Explicit `--input` bypasses metadata policies.

## Selecting Roots

- `--package NAME` selects one or more package roots.
- `--workspace` validates every package marked `root = true` independently.
- Multiple marked roots require one of those selectors.
- If no roots are marked, workspace and member metadata form one legacy aggregate.
- Repeatable `--input FILE` overrides metadata and scanning completely.

## Rust Source Scanning

`sources = true` scans physical `.rs` files under `src`, `tests`, `examples`,
and `benches`, plus non-build Cargo target entry files. A build script inside
a scanned directory can still be found by the physical scan. YAML and Markdown
are never scanned and must be listed in `files`. The root and included
packages contribute configured files in traversal order. Scanned paths are then
appended in lexical order across those packages. Canonical duplicates keep the
first occurrence, so an explicit file takes precedence over a scan of that file.

Workspace-level `sources = true` enables scanning for each package participating
in the selected document, including its explicitly included packages. It does
not pull unrelated members into that document. A package's `sources = false`
does not override workspace-wide scanning; with workspace scanning disabled,
packages can still opt in individually.

Scanning is not module resolution. Unreferenced files and disabled `cfg` branches
participate. The scanner does not execute macros or build scripts, follow
`include!`, traverse symlink directories, or discover unrelated TOML files.

Marker-free Rust files must parse but are omitted from the joined document and
reported resource count. Explicitly listed Markdown files without recognized
ReqIF fences are likewise omitted.

## Generated Source Hierarchy

`source-hierarchy = true` on a selected root generates a dedicated ReqIF
`Specification` representing the assembled physical sources. Included packages
become package nodes. TOML, YAML, Markdown, and Rust resources containing resolved
`SpecObject`s become resource nodes, and inline Rust modules containing objects
become nested module nodes. Source-authored objects are referenced beneath their
resource or nearest inline module in source order.

The view is deliberately physical and syntactic. It does not resolve `mod foo;` to
`foo.rs`, infer Cargo module ownership, or turn directories into semantic Rust
modules. Moving a resource or inline module changes the generated grouping and
hierarchy IDs but not authored requirement IDs. Empty resources and modules are
omitted. Explicit `--input` bypasses metadata and therefore does not enable this
feature.

Generated package, TOML-resource, YAML-resource, Markdown-resource, Rust-resource,
and module objects use reserved `REQIF-SOURCE-*` types. They are ordinary ReqIF
objects in the resulting store and XML. Their hierarchy nodes do not set
`IS-TABLE-INTERNAL`.
