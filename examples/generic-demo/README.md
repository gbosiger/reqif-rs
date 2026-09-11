# Generic ReqIF Demo

This example uses compact TOML for one object and shared definitions, plus exact
Rustdoc fences for two objects and one typed relation. Cargo metadata enables an
ordinary generated ReqIF specification organized by package, resource, and inline
module. It needs no application ReqIF dependency, generated requirement API, or
project annotation vocabulary.

```sh
cargo run -p cargo-req -- --package reqif-generic-demo check
```

See the book's [generic demo walkthrough](../../book/src/examples/generic-demo.md).
