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
properties, and `values`. Relations also contain `source` and `target`. Native
boolean, integer, real, string, date, and XHTML values become Lua scalars;
enumeration selections become arrays of literal identifiers.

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

`severity` is `error` or `warning`. `subject` and `related` use the same model
identifiers as `reqif.find`. They resolve to the original model locations.
Alternative IDs are navigation hints and cannot be used to address reports.
Unknown report fields or identifiers fail script execution.

Each script receives a fresh vendored Lua 5.4 VM. Filesystem, process, package,
debug, and dynamic-code facilities are unavailable. Memory and instruction limits
bound execution. Automatic policy hooks cannot print; the explicit `lua` command can.
Scripts cannot mutate `Store`. Safe transformations remain deferred to a validated
edit-plan API.
