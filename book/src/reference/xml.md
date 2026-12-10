# XML Exchange

`reqif-xml` provides `XmlLoader`, `load`, and `emit` for input and
`write(&Store, impl Write)` for output. The namespace-aware parser retains original
UTF-8 byte positions and disables DTDs. Loading still returns an unjoined resource;
`Store::join` remains the semantic validation boundary.

The loader ignores root `xsi:schemaLocation` in the XML Schema instance namespace
without loading the indicated schemas. It trims XML whitespace from the ends of
model identifiers and references while preserving their original diagnostic byte
spans. Alternative IDs and ordinary strings retain their whitespace after XML parsing.

The writer emits UTF-8 XML in the ReqIF namespace. It maps authored/model version
`1.2` to XML header version `1.0`, as required by the published ReqIF XSD, and the
loader maps that XML version back to `1.2`.

Before writing, the exporter checks supported nodes, attributes, associations,
payloads, and XML 1.0 characters. It escapes text and preserves tabs and line
endings with numeric character references. Unsupported model content causes an
error instead of being silently omitted.

All ReqIF datatype families, including enumeration literals, selections, and
defaults, are imported and exported within the validated profile.

Alternative IDs use the standard same-named association wrapper and record:

```xml
<ALTERNATIVE-ID>
  <ALTERNATIVE-ID IDENTIFIER="reqif-rust:module::item"/>
</ALTERNATIVE-ID>
```

Repeated names here do not represent duplicate alternative IDs. Exported relation
`SOURCE` and `TARGET` values are identifiers of actual validated objects even when
generated IDs are opaque.

The library writer does not flush, and an I/O failure can leave partial output. The
CLI adds temporary-file persistence for file destinations. Neither API runs an
external XSD validator.
