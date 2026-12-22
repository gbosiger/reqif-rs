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
provide a fence. Expressions such as `#[doc = include_str!(...)]` are not
evaluated. The decoded text is parsed as TOML; declarations, values, and
diagnostics refer to the original Rust bytes, including escape sequences.
Fence-structure errors point at the fence opener.

Supported sites include ordinary items (including local items) and impl methods.
Inner attributes on a module or method apply to that item; crate-level inner
attributes are ignored. Fields, variants,
parameters, expressions, trait methods, foreign items, associated const/type
attributes, and opaque macro templates are not sites. Direct attributes on parsed
`cfg` branches participate; `cfg_attr` is not expanded. Imports, aliases,
reexports, modules, and `include!` are not resolved.

Lexical locators do not distinguish trait implementations of the same type with
the same method name. An unnamed item uses its enclosing context, which may be
empty. Navigation hints may therefore coincide; generated identifiers still
have to be unique.

Fence values use the same TOML syntax as standalone files, including multiline
inline tables with trailing commas. Write fields directly in the fence body;
table headers and arrays of tables are not allowed. Model validation still
occurs only after all shared TOML, YAML, Markdown, and Rust resources are joined.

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
configured declaration and annotation attributes, these bare names are always
interpreted as low-level ReqIF declarations. Bare raw spellings such as
`#[r#reqif_hierarchy(...)]` have the same meaning, as does `#[r#doc = "..."]`
for `#[doc = "..."]`. A leading `::` or a path qualifier prevents this
unconditional interpretation; see the [project path rules](annotations.md).
