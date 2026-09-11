# Parser Adapters

`reqif-core` exposes two small extension points:

```rust,ignore
trait ResourceLoader: Sync {
    fn load(&self, source: LoadedSource)
        -> Result<ResourceStore, Vec<Diagnostic>>;
}

trait EventSink {
    fn emit(&mut self, event: Event<'_>, span: Range<usize>)
        -> Result<(), Diagnostic>;
}
```

A statically linked parser normally creates a `ResourceBuilder`, emits model events,
and finishes one unjoined resource. Cross-resource semantics always remain in
`Store::join`.

TOML and XML keep their spelling tables local. Scalar legality, containment,
cardinality, and association targets come from the core model. Compact TOML,
compact YAML, Markdown, and Rust retain generic authoring declarations for batch
resolution before emitting concrete model events. The YAML adapter converts its
strict scalar/mapping/sequence subset directly into generic spanned authoring
values. The Markdown adapter extracts recognized top-level fences and delegates
their bodies to that YAML parser; it does not render Markdown.

The current CLI selects TOML, YAML, Markdown, Rust, and XML loaders by file
extension. Introduce a CLI-side parser registry when the hardcoded table becomes
unwieldy; extension selection is application policy and does not belong in
`reqif-core`.

Rust trait objects are not a stable dynamic-library plugin ABI. Runtime plugins
should use a separately versioned subprocess protocol carrying source metadata,
events, and diagnostics. The host should continue feeding plugin events through
`ResourceBuilder` and retain `Store::join` as the validation authority.
