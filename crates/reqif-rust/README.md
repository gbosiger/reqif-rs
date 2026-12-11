# reqif-rust

`reqif-rust` extracts ReqIF declarations from exact Rustdoc `reqif-spec`,
`reqif-relation`, `reqif-specification`, and `reqif-hierarchy` fences. It also
collects syntax-only project attributes whose exact paths and model mappings
are configured in compact TOML.

Named declaration profiles also support attributes such as
`#[tool_req(id = "tool_req__login", content = "Users shall log in.", version = 1)]`.
Optional profile link fields create typed relations from that declared object.

````rust
/// ```reqif-spec
/// id = "REQ-001"
/// type = "SOT-REQ"
/// values = { text = "Users shall be able to log in." }
/// ```
fn login() {}
````

The loader parses source without compiling it or expanding macros. It retains
spanned declarations for cross-resource resolution by `Store::join`; files
without ReqIF markers still must parse as Rust.

See [Rust declarations](../../book/src/authoring/rust.md),
[project annotations](../../book/src/authoring/annotations.md), and
[source provenance](../../book/src/reference/provenance.md) in the book.
