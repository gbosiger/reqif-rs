# Generic ReqIF Demo

This workspace library demonstrates the generic ReqIF-only primary surface. Its
application code uses exact Rustdoc `reqif-spec` fences for a user requirement and
a software requirement, plus a `reqif-relation` fence for an explicit typed refines
relation. Both relation endpoints are direct declarations.

`document.toml` supplies the explicit document header; `requirements.toml` supplies
the defaults, datatype, attribute definition, object type, and relation type. The
package has no application dependencies, custom project macro crate, or project
annotation vocabulary. Static collection reads the source fences directly.

From the workspace root, validate this standalone document by selecting its package
root:

```sh
cargo run -p cargo-req -- --package reqif-generic-demo check
```

The package metadata lists `document.toml` first, followed by `requirements.toml`,
and enables Rust source discovery. The header is ordinary ReqIF content, not a
special Cargo metadata field. It has no ReqIF package dependencies unless they are
listed explicitly in `includes`.
