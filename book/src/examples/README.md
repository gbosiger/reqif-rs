# Examples

The workspace examples are independent document roots and executable integration
tests.

- [Generic Demo](generic-demo.md) uses compact TOML and Rustdoc declarations only.
- [Coverage Demo](coverage-demo.md) adds project-owned implementation and test
  annotations plus a custom policy.
- [Eclipse S-Core Demo](s-core-demo.md) generates a complete structural profile.
- [Lua Policy Demo](lua-policy-demo.md) runs reusable policy after joining.

Validate all roots independently:

```sh
cargo req --workspace check
```
