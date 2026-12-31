# reqif-rs

## Requirements That Can Travel

Requirements are often distributed across documents, issue trackers, specialist
tools, and source code. Moving them between products or teams can lose structure:
identifiers become plain text, relationships disappear, and custom fields need to
be recreated by hand.

The Requirements Interchange Format (ReqIF) is an OMG standard for exchanging
structured requirements. A ReqIF document can describe more than requirement text.
It can carry stable identifiers, custom datatypes and attributes, requirement
types, hierarchy, and typed relationships between objects. This allows a team to
model the information its process needs and exchange that model with another tool,
product, supplier, or organization.

ReqIF is an interchange format rather than a prescribed requirements methodology.
Teams define the types and fields that fit their domain. For example, one project
might define requirement attributes for status, priority, verification method, and
owner, while another uses different fields. The exchanged document preserves those
definitions together with their values and relationships.

## What reqif-rs Offers

`reqif-rs` is an early ReqIF 1.2 toolchain for Rust projects. Its command-line
tool is the `cargo-req` binary, normally invoked as `cargo req`. It lets projects:

- Define custom requirement datatypes, attributes, object types, and relation types.
- Author shared model configuration and requirements in compact TOML or YAML.
- Extract YAML-backed declarations from explicit top-level Markdown fences without
  rendering the surrounding document.
- Declare requirements and relations beside relevant Rust items using Rustdoc.
- Map project-owned attributes, such as implementation or test markers, into typed
  ReqIF objects and relations.
- Combine resources from multiple workspace packages into one validated document.
- Preserve source locations so exchanged records can be traced back to their
  authored TOML, YAML, Markdown, or Rust declarations.
- Import and export ReqIF XML for exchange across tools, products, and teams.
- Apply project-specific TOML or Lua policies after core validation and query a
  local SQLite snapshot of the validated model.

The toolchain loads a deliberately limited, validated ReqIF profile from compact
TOML or YAML, structural TOML, declarations in Markdown or Rust documentation, and
ReqIF XML. All authoring forms produce the same core model and use the same
validation path.

## Workspace Components

- `reqif-core` owns the schema, resource builder, validation, and read-only store.
- `reqif-toml`, `reqif-yaml`, `reqif-md`, `reqif-rust`, and `reqif-xml` translate
  source formats into core data.
- `reqif-policy` evaluates declarative TOML rules over validated documents.
- `reqif-lua` runs sandboxed read-only policy and query scripts.
- `cargo-req` discovers resources, runs validation and policy, exports ReqIF XML,
  and builds and queries SQLite indexes.
- The [examples](examples/README.md) cover authoring, validation, and policy.

The project does not claim complete ReqIF or XSD conformance. Unsupported content
is rejected rather than silently discarded.

Start with [Getting Started](getting-started.md), then choose
[Compact TOML](authoring/compact-toml.md),
[Compact YAML](authoring/compact-yaml.md), [Markdown](authoring/markdown.md), or
[Rust Declarations](authoring/rust.md).
