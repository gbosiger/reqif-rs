# Compile-Time Model

`reqif-core::model` is the sole structural authority. The node registry generates
marker types, `ReqIfNodeKind`, and descriptors. Classes declare one direct base and
only their local attributes and associations; inherited properties are resolved
centrally.

Constant checks reject inheritance cycles, concrete base classes, duplicate or
redeclared inherited properties, invalid reference targets, associations without
concrete targets, and mismatched default-value/definition families.

Clients can declare checked schema edges:

```rust
use reqif_core::model::{
    kinds::ReqIfAssociationRole as R,
    nodes::{ReqIfContent, ReqIfDatatypeDefinitionString},
    schema::SchemaEdge,
};

const STRING_DATATYPE: SchemaEdge<ReqIfContent, ReqIfDatatypeDefinitionString> =
    SchemaEdge::new(R::Datatypes);
```

A wrong role or target fails compilation in const context. These checks establish
model consistency; they cannot validate runtime document values or prove normative
ReqIF conformance.

`SchemaCursor` uses the same metadata for dynamic paths. It accepts concrete
subclasses in abstract containment slots and retains incoming roles, but does not
traverse references or validate document occurrences.
