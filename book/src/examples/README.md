# Examples

The workspace examples are independent document roots and executable integration
tests.

- [Generic Demo](generic-demo.md) uses compact TOML and Rustdoc declarations only.
- [Coverage Demo](coverage-demo.md) adds project-owned implementation and test
  annotations plus a custom policy.

Validate both roots independently:

```sh
cargo req --workspace check
```
