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

Supported sites include ordinary items and impl methods. Fields, variants,
parameters, expressions, trait methods, foreign items, associated const/type
attributes, and opaque macro templates are not sites. All parsed `cfg` branches
participate; imports, aliases, reexports, modules, and `include!` are not resolved.

Fence values use TOML syntax. Model validation still occurs only after all shared
TOML and Rust resources are joined.
