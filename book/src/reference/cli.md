# Command Line

```text
cargo req [OPTIONS] <check|export|index|lua>
```

Important options can appear before or after the subcommand:

- `--manifest-path Cargo.toml` selects Cargo discovery.
- `--package NAME` or `-p NAME` selects a root and is repeatable.
- `--workspace` selects every marked root independently.
- `--input FILE` is repeatable and overrides discovery.
- `--jobs N` bounds concurrent resource loading and must be nonzero.
- `--format xml` selects the export format.
- `--output PATH` selects an XML file, a multi-root export directory, or a
  SQLite index file. `-` means stdout for XML export only.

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

`check`, `export`, and `index` run metadata-configured Lua policies. Policy
errors and Lua execution failures stop the command; warnings do not. Policies
run before writing XML or publishing an index. Use
`cargo req --package NAME lua SCRIPT` to load and join a document, skip metadata
policies, and run one explicit script with `print` enabled.

Multi-root export requires an existing output directory and writes one
`<package>.reqif` file per root. Multiple roots cannot be exported to stdout.

## Local requirement index

```sh
cargo req --package reqif-coverage-demo index --output coverage.sqlite
```

`index` applies the normal source selection, joins and validates every selected
document, and writes one SQLite file. With `--workspace`, one file contains
separate document scopes for the independently validated package roots. Give
an explicit output file in an existing directory. Repeat the command to refresh:
it replaces the complete snapshot, removing entries no longer in the sources.
The command refuses to overwrite an unrelated file. On failure, an existing
snapshot remains in place. Open it read-only between builds, and rebuild after
changing the selected sources or their configuration. Project files remain
authoritative, and neither `check` nor XML export needs the index. Snapshot
replacement does not coordinate concurrent writers or guarantee crash durability.

### Snapshot schema

The SQLite application ID is `RQIX` and `user_version` is `1`. The singleton
`snapshot` row contains the selection root (`root_path`) and the UTC build time
(`built_at`). `documents.name` is the
document scope: the Cargo package name for a selected package root, `workspace`
for aggregate workspace discovery, or `input` for explicit `--input`.

Both `objects` and `relations` include `document`, `id`, `type_id`, `long_name`,
`description`, `last_change`, and `values_json`. The IDs are ReqIF identifiers within the
document scope. An authored attribute value is keyed by its definition ID in
`values_json`, with a `kind` and a native JSON `value`. Enumeration values are
arrays of literal IDs, for example `{"AD-STATUS":{"kind":"enumeration","value":["DRAFT"]}}`.
Missing values are omitted; default values are not materialized. Relations
additionally record `source_id` and `target_id` in that same document.

The rows record `source_path`, `byte_start` and `byte_end` (half-open UTF-8 byte
offsets), and `source_line` and `source_column` (one-based). Resolve a relative
`source_path` against `root_path`. Positions can be absent when the model
does not provide an original source span. Paths that cannot be represented as
UTF-8 are omitted; the selection root must be UTF-8. `alternative_id` is
separate and may be a lexical Rust item name or a locator from an imported
document; it does not replace the record's original file location.
