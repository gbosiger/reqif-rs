---
name: reqif-query
description: Use the local ReqIF index to find a requirement, locate its declared implementation or tests, or trace typed links before changing code.
---

# Find and trace project requirements

1. Use the project's configured requirement root. Build or refresh an index from
   the source checkout, using a local scratch path in an existing directory:

   ```sh
   cargo req --package reqif-coverage-demo index --output /path/to/coverage.sqlite
   ```

   Substitute the project's package and output path. `--workspace` indexes
   marked roots independently. If the installed CLI lacks `index` or `query`,
   use `cargo run --locked -p cargo-req --` from this repository in place of
   `cargo req`. A failed refresh leaves an older snapshot; report the failure
   instead of relying on that snapshot as current evidence.

2. Verify scope and freshness. Set `db` to the index path, then run:

   ```sh
   cargo req query --index "$db" documents
   ```

   Check `snapshot.root_path`, `snapshot.built_at`, and `documents`. Select the
   correct `--document NAME` when there is more than one scope. Do not mix
   evidence from different scopes. If relevant files, metadata, or policies
   have changed since the build, refresh. Queries do not check for staleness.

3. Use an exact requirement ID, or use `objects --type TYPE_ID` with the
   project's type ID to find it. For the coverage demo:

   ```sh
   cargo req query --index "$db" --document reqif-coverage-demo get SWRS-DEMO-ADD
   cargo req query --index "$db" --document reqif-coverage-demo neighbors SWRS-DEMO-ADD \
     --direction incoming --relation-type TYPE-DEMO-IMPLEMENTS --object-type TYPE-DEMO-IMPLEMENTATION
   cargo req query --index "$db" --document reqif-coverage-demo neighbors SWRS-DEMO-ADD \
     --direction incoming --relation-type TYPE-DEMO-TESTS
   ```

   Relation types and orientation are project-defined. Consult the authored
   profile or inspect `neighbors` in both directions without type filters to
   discover the actual relation types. Do not assume the demo IDs are portable.
   The demo implementation result is `IMPL-FN-ADD` (`Adder::add`); the test
   relation points from `TST-ADDS_WITHOUT_OVERFLOW` and is a separate claim.

4. Open the reported `object.source.path` at `source.line` and `source.column`
   for both the requirement and the evidence. Resolve relative paths against
   `snapshot.root_path`. If only byte offsets are available, use them in the
   original file. Cite the requirement ID, relation ID and type, related
   object ID, and the original locations you could verify. `alternative_id`
   may name a Rust item or external locator; it is not a local filesystem path.
   An empty `neighbors` array means no evidence matched the chosen filters in
   that snapshot. If there is no local source location, say the declaration
   or code location is unknown. A declared link does not establish that the
   code satisfies the requirement or that a test passed.

5. Before editing, follow selected relation types in the appropriate direction:

   ```sh
   cargo req query --index "$db" --document reqif-coverage-demo impact SWRS-DEMO-ADD \
     --direction incoming --relation-type TYPE-DEMO-IMPLEMENTS --max-depth 3 --limit 20
   ```

   Cite the `affected[].path` relation IDs and types to explain why an object
   might be affected. Treat `complete: false` as partial evidence; report
   `truncated_by` and increase the bound if the task needs the rest of the
   traversal. Even a complete result covers only the queried scope, direction,
   relation types, and snapshot. An unknown ID is an error, not an empty
   result.

See the [CLI reference](../../../book/src/reference/cli.md#local-requirement-index)
for JSON fields and ordering.
