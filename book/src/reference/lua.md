# Lua Policies

Lua policies query a validated immutable document. Configure automatic policy hooks:

```toml
[package.metadata.req]
policies = ["requirements/policy.lua"]
```

`check` and `export` execute these scripts after `Store::join`. The explicit command
loads the same document but skips metadata policy hooks:

```sh
cargo req --package my-package lua scripts/report.lua
```

For a data-driven policy, configure the script and its JSON file together:

```toml
[package.metadata.req]
policies = [{ script = "requirements/policy.lua", data = "requirements/rules.json" }]
```

Both paths are relative to the owning manifest. The CLI parses the data for
that script's VM; the script cannot read files directly. The JSON is available as
`reqif.data`: objects and arrays are Lua tables, and JSON `null` is an opaque,
non-`nil` value. `getmetatable(array)` returns `"json-array"` to distinguish
arrays from objects. `reqif.data` is `nil` for a script without a configured file.
An explicit `lua SCRIPT --data FILE` can supply the same JSON input using
current-directory-relative paths. It still skips all metadata policies.

## API

`reqif.api_version` is `1`. The query functions are:

```lua
reqif.find("REQ-001")
reqif.objects("SOT-REQUIREMENT")
reqif.relations("SRT-VERIFIES")
reqif.value("REQ-001", "AD-STATUS")
reqif.incoming("REQ-001", "SRT-VERIFIES")
reqif.outgoing("REQ-001")
```

Objects and relations are detached tables containing `id`, `kind`, `type`, standard
properties, and `values`. Editing a table changes only that copy. Relations also
contain `source` and `target`. Native boolean, integer, real, string, date, and
XHTML values become Lua scalars;
enumeration selections become arrays of literal identifiers.
`find` returns `nil` for an unknown identifier. `value` returns `nil` for
an unknown identifier or absent explicit value; it does not apply definition
defaults. `incoming` and `outgoing` reject unknown endpoint identifiers.

`reqif.regex(pattern)` compiles a UTF-8 expression in
[Rust regex syntax](https://docs.rs/regex/#syntax) and returns a function that
tests whether a string contains a match. Anchor the expression for a prefix or
whole-string match. One run can compile at most 128 expressions of up to 1,024
bytes each; compiled expressions also have size limits.

Report structured policy results with:

```lua
reqif.report({
    severity = "error",
    rule = "requirement.status",
    subject = "REQ-001",
    related = {"TEST-001"},
    message = "requirement status must be valid",
})
```

`severity` is the string `"error"` or `"warning"`; `rule` and `message` must be
nonempty strings. `subject` accepts a model identifier or a snapshot.
`related` accepts a single identifier or a dense array of identifiers or
snapshots; a gap or non-array key is an error. Both fields are optional.
Report text and identifiers must be valid UTF-8. Identifiers use the same model
namespace as `reqif.find` and resolve to the original model locations.
Alternative IDs are navigation hints and cannot be used to address reports.
Unknown report fields or identifiers are rejected.

Each script receives a fresh vendored Lua 5.4 VM. Filesystem, process, package,
debug, and dynamic-code facilities are unavailable. The memory limit applies to
the Lua allocator after VM initialization; the instruction hook checks every
1,000 VM instructions.
If execution reaches a sample beyond the configured budget, it cannot return
diagnostics successfully, even if the script handles the hook error. The library
rejects a zero instruction limit and memory limits outside `1..=isize::MAX` bytes.
Neither VM control sets a wall-clock deadline or accounts for Rust-side work
and allocations, including JSON parsing, regex work, the detached model index,
and stored diagnostics.

Automatic policy hooks cannot print; the explicit `lua` command can. If
execution fails, the library returns a script error without the diagnostics
accumulated by that run. On successful execution, the library returns warnings
and reported errors in report order. Reported errors cause the CLI to exit
unsuccessfully.
Scripts cannot mutate `Store`. Safe transformations remain deferred to a
validated edit-plan API.
