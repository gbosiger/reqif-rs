# Rust Declarations

Remove an object's TOML declaration and place one exact `reqif-spec` fence on an
ordinary Rust item or impl method:

````rust
/// Authenticates a user before granting access.
///
/// ```reqif-spec
/// id = "REQ-001"
/// type = "SOT-REQ"
/// values = { text = "Users shall be able to log in." }
/// ```
fn login() {}
````

Relations use an exact `reqif-relation` fence:

````rust
/// ```reqif-relation
/// id = "REL-B-A"
/// type = "SRT-REFINES"
/// source = "REQ-B"
/// target = "REQ-A"
/// ```
fn refines() {}
````

The source is parsed without compilation or macro expansion. One fence is allowed
per supported site. Other fences and documentation are ignored.
Put the opening marker and the closing backticks on their own Rustdoc lines.
Inline backticks inside a TOML value remain part of that value.
Literal `#[doc = "..."]` and raw-string `#[doc = r#"..."#]` attributes can also
provide a fence. The decoded text is parsed as TOML, and declaration and value
locations refer to the original Rust bytes, including any escape sequences.

Supported sites include ordinary items and impl methods. Fields, variants,
parameters, expressions, trait methods, foreign items, associated const/type
attributes, and opaque macro templates are not sites. All parsed `cfg` branches
participate; imports, aliases, reexports, modules, and `include!` are not resolved.

Fence values use TOML syntax. Model validation still occurs only after all shared
TOML, YAML, Markdown, and Rust resources are joined.

Low-level `reqif-specification` and `reqif-hierarchy` fences declare document
structure. A hierarchy declaration uses `parent` to name a compact specification
or another hierarchy declaration:

````rust
/// ```reqif-hierarchy
/// id = "H-REQ-001"
/// parent = "SPEC-SYSTEM"
/// object = "REQ-001"
/// ```
fn hierarchy() {}
````

Projects may provide pass-through `#[reqif_specification(...)]` and
`#[reqif_hierarchy(...)]` procedural attributes with the same fields. Unlike
configured declaration and annotation attributes, these two exact bare names are
always interpreted as low-level ReqIF declarations.
