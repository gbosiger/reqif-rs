# Supported Profile

The validated profile currently supports:

- ReqIF headers
- All ReqIF datatype families: string, boolean, integer, real, date, XHTML, and
  enumeration
- Matching attribute definitions and values
- Object, specification, relation, and relation-group types
- Objects and typed relations
- Specifications and nested hierarchy
- Alternative IDs and supported defaults

Relation-group instances and tool-extension payloads remain unsupported.

Native values are interpreted through the resolved definition's datatype, not their
literal appearance. Dates require RFC3339 strings or TOML datetime literals.
Integer literals may supply real values. String lengths count Unicode characters.

Enumeration literals are identifiable children of one enumeration datatype. Their
integer keys must be unique within that datatype. Selections must reference literals
owned by the definition's datatype, cannot repeat a literal, and must respect the
definition's `multi_valued` setting. These rules also apply to enumeration defaults.

XHTML is normalized into namespace-qualified content and checked conservatively.
Malformed or unsupported markup, foreign namespaces, DTDs, and processing
instructions are rejected. This is not full XSD validation or a browser-sanitizer
guarantee.

A successfully parsed resource is not yet a valid document. `Store::join` checks
identifiers, timestamps, references, ownership, duplicate values, datatype
constraints, enumeration membership and multiplicity, cardinalities, and the
supported XHTML profile.

Neither CLI command invokes an external XSD validator, and successful validation is
not a claim of complete ReqIF conformance.
