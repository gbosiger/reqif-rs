# Workspace Discovery

Without `--input`, `cargo req` reads Cargo metadata:

```toml
[package.metadata.req]
root = true
files = ["requirements/document.toml", "requirements.toml"]
sources = true
includes = ["shared-requirements"]
```

`files` are relative to the package manifest and retain their order. The ReqIF
header is ordinary authored content, conventionally in the first file. A complete
document must contain exactly one header after compact defaults are resolved.

`includes` names workspace packages containing headerless fragments. Includes are
ordered, explicit, and independent of Cargo dependencies. Missing, duplicate, and
cyclic includes are errors.

## Selecting Roots

- `--package NAME` selects one or more package roots.
- `--workspace` validates every package marked `root = true` independently.
- Multiple marked roots require one of those selectors.
- If no roots are marked, workspace and member metadata form one legacy aggregate.
- Repeatable `--input FILE` overrides metadata and scanning completely.

## Rust Source Scanning

`sources = true` scans physical `.rs` files under `src`, `tests`, `examples`, and
`benches`, plus Cargo target entry files except build scripts. Paths are sorted and
deduplicated canonically after configured files.

Scanning is not module resolution. Unreferenced files and disabled `cfg` branches
participate. The scanner does not execute macros or build scripts, follow
`include!`, traverse symlink directories, or discover unrelated TOML files.

Marker-free Rust files must parse but are omitted from the joined document and
reported resource count.
