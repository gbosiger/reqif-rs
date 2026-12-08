# Model Metadata

`reqif-core::model` is the structural authority. Its static schema generates
`ReqIfNodeKind`, the concrete-kind registry, and class descriptors. Classes
declare at most one direct base and only their local attributes and associations.
Schema queries resolve inherited properties.

Workspace tests check for inheritance cycles, concrete base classes, duplicate or
redeclared inherited properties, invalid reference targets, associations without
concrete targets, and mismatched default-value and definition families.

Adapters can ask whether a containment role accepts a concrete kind:

```rust
use reqif_core::model::{
    ReqIfAssociationKind as Role, ReqIfNodeKind as Kind, ReqIfNonAbstractNodeKind,
};

let string_datatype = ReqIfNonAbstractNodeKind::new(Kind::DatatypeDefinitionString)
    .expect("string datatypes are concrete");
assert!(Kind::Content.contains(Role::Datatypes, string_datatype));
```

This query checks class compatibility. Counts, required properties, reference
resolution, and datatype constraints are checked on actual documents by the
builder and join. Neither layer establishes full ReqIF conformance.

`SchemaCursor` uses the same metadata for dynamic paths. It accepts concrete
subclasses in abstract containment slots and retains incoming roles, but does not
traverse references or validate document occurrences.
