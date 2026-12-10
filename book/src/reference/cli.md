# Command Line

```text
cargo req [OPTIONS] <check|export|lua>
```

Important options can appear before or after the subcommand:

- `--manifest-path Cargo.toml` selects Cargo discovery.
- `--package NAME` or `-p NAME` selects a root and is repeatable.
- `--workspace` selects every marked root independently.
- `--input FILE` is repeatable and overrides discovery.
- `--jobs N` bounds concurrent resource loading and must be nonzero.
- `--format xml` selects the export format.
- `--output PATH` selects a file or multi-root directory; `-` means stdout.

Choose only one of `--input`, `--package`, and `--workspace`, even if the
options are on opposite sides of the subcommand.

Supported inputs are `.toml`, `.yaml`, `.yml`, `.md`, `.rs`, `.reqif`, and `.xml`.
YAML is compact authoring input, and Markdown extracts recognized ReqIF fences
without rendering other content. Marker-free Markdown and Rust resources are
omitted. Stdin input is not supported.

`check` reports joined resources, `SpecObject`s, total nodes, and configured Lua
policy count. It runs metadata policies after every selected document has joined;
project-specific Rust tests remain separate.

`export` validates before serialization. For file output, it checks that no
destination aliases an input or policy, including through symlinks, and writes
and flushes all XML to temporary files in the destination directory before
replacing any outputs. Existing outputs survive validation or staging failures.
Each file replacement is atomic; if a later replacement fails, earlier files
may already have been updated.

Both `check` and `export` run metadata-configured Lua policies. Policy errors and Lua
execution failures stop the command; warnings do not. Policies run before any XML is
written. Use `cargo req --package NAME lua SCRIPT` to load and join a document, skip
metadata policies, and run one explicit script with `print` enabled.

Multi-root export requires an existing output directory and writes one
`<package>.reqif` file per root. Multiple roots cannot be exported to stdout.
