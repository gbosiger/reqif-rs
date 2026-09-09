# Command Line

```text
cargo req [OPTIONS] <check|export>
```

Important options can appear before or after the subcommand:

- `--manifest-path Cargo.toml` selects Cargo discovery.
- `--package NAME` or `-p NAME` selects a root and is repeatable.
- `--workspace` selects every marked root independently.
- `--input FILE` is repeatable and overrides discovery.
- `--jobs N` bounds concurrent resource loading and must be nonzero.
- `--format xml` selects the export format.
- `--output PATH` selects a file or multi-root directory; `-` means stdout.

Supported inputs are `.toml`, `.rs`, `.reqif`, and `.xml`. Stdin input is not
supported.

`check` reports joined resources, `SpecObject`s, and total nodes. It does not run
project-specific tests or policies.

`export` validates before serialization. File output is written and flushed through
a temporary file in the destination directory before atomic persistence. Existing
output survives validation or serialization failure. Canonical output paths that
alias inputs, including symlinks, are rejected.

Multi-root export requires an existing output directory and writes one
`<package>.reqif` file per root. Multiple roots cannot be exported to stdout.
