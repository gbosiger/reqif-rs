# ReqIF TOML Parser Goal

The `reqif-toml` crate is intended to provide a human-friendly TOML authoring
format which can be converted to a ReqIF 1.2 document. The example below is a
single draft document covering the main ReqIF concepts. It describes the target
TOML model; parser support is not implemented yet.

```toml
# The ReqIF document root. `lang` is the default language for textual content.
[reqif]
lang = "en"

# Exchange-document metadata. The identifier and creation time identify the
# document itself, not one of the requirements inside it.
[reqif.header]
identifier = "DOC-001"
creation_time = "2026-07-31T12:00:00Z"
repository_id = "requirements-repository"
reqif_tool_id = "cargo-reqif2"
reqif_version = "1.2"
source_tool_id = "example-authoring-tool"
title = "Example System Requirements"
comment = "Complete ReqIF TOML design example"

# Tool extensions preserve vendor-specific content which is outside the
# standard ReqIF model. Their payload is intentionally opaque to ReqIF.
[[reqif.tool_extensions]]
name = "example-tool-view"
content = "<view name=\"All requirements\"/>"

# ---------------------------------------------------------------------------
# Datatypes
# ---------------------------------------------------------------------------

# Every datatype is identifiable and belongs to the document content.
[[reqif.content.datatypes.string]]
identifier = "DT-TITLE"
long_name = "Title"
max_length = 200

[[reqif.content.datatypes.xhtml]]
identifier = "DT-RICH-TEXT"
long_name = "Rich text"

[[reqif.content.datatypes.boolean]]
identifier = "DT-BOOLEAN"
long_name = "Boolean"

[[reqif.content.datatypes.date]]
identifier = "DT-DATE"
long_name = "Date"

[[reqif.content.datatypes.integer]]
identifier = "DT-PRIORITY"
long_name = "Priority"
min = 1
max = 5

[[reqif.content.datatypes.real]]
identifier = "DT-COVERAGE"
long_name = "Coverage"
min = 0.0
max = 100.0
accuracy = 2

# Enumeration literals are identifiable and owned by their enumeration type.
[[reqif.content.datatypes.enumeration]]
identifier = "DT-STATUS"
long_name = "Requirement status"

[[reqif.content.datatypes.enumeration.specified_values]]
identifier = "ENUM-DRAFT"
long_name = "Draft"
key = 1

[[reqif.content.datatypes.enumeration.specified_values]]
identifier = "ENUM-APPROVED"
long_name = "Approved"
key = 2

# ---------------------------------------------------------------------------
# SpecTypes and attribute definitions
# ---------------------------------------------------------------------------

# A SpecType owns attribute definitions, which reference datatypes. Objects,
# specifications, and relations carry values; relation groups do not.
[[reqif.content.spec_types.spec_object_types]]
identifier = "TYPE-REQUIREMENT"
long_name = "Requirement"

[[reqif.content.spec_types.spec_object_types.attributes]]
identifier = "ATTR-DESCRIPTION"
long_name = "Description"
datatype = "DT-RICH-TEXT"

[[reqif.content.spec_types.spec_object_types.attributes]]
identifier = "ATTR-TITLE"
long_name = "Title"
datatype = "DT-TITLE"

[[reqif.content.spec_types.spec_object_types.attributes]]
identifier = "ATTR-STATUS"
long_name = "Status"
datatype = "DT-STATUS"
multi_valued = false

[[reqif.content.spec_types.spec_object_types.attributes]]
identifier = "ATTR-PRIORITY"
long_name = "Priority"
datatype = "DT-PRIORITY"

# A specification type can also define attributes for a Specification.
[[reqif.content.spec_types.specification_types]]
identifier = "TYPE-SPECIFICATION"
long_name = "Specification metadata"

# Relations and relation groups have distinct type categories.
[[reqif.content.spec_types.spec_relation_types]]
identifier = "TYPE-TRACE"
long_name = "Trace relationship"

[[reqif.content.spec_types.relation_group_types]]
identifier = "TYPE-TRACE-GROUP"
long_name = "Traceability group"

# ---------------------------------------------------------------------------
# SpecObjects and attribute values
# ---------------------------------------------------------------------------

# SpecObjects are the identifiable requirement objects. Their values refer to
# attribute definitions through the `definition` field.
[[reqif.content.spec_objects]]
identifier = "REQ-001"
long_name = "The system shall authenticate users"
type = "TYPE-REQUIREMENT"

[[reqif.content.spec_objects.values.xhtml]]
definition = "ATTR-DESCRIPTION"
value = "<p>The system shall authenticate users before granting access.</p>"

[[reqif.content.spec_objects.values.string]]
definition = "ATTR-TITLE"
value = "User authentication"

[[reqif.content.spec_objects.values.enumeration]]
definition = "ATTR-STATUS"
values = ["ENUM-APPROVED"]

[[reqif.content.spec_objects.values.integer]]
definition = "ATTR-PRIORITY"
value = 1

[[reqif.content.spec_objects]]
identifier = "REQ-002"
long_name = "The system shall expire inactive sessions"
type = "TYPE-REQUIREMENT"

[[reqif.content.spec_objects.values.xhtml]]
definition = "ATTR-DESCRIPTION"
value = "<p>Inactive sessions shall expire after the configured timeout.</p>"

# ---------------------------------------------------------------------------
# Specifications and hierarchy
# ---------------------------------------------------------------------------

# A Specification is the root of a requirements hierarchy. Hierarchy nodes
# reference SpecObjects; they do not duplicate the requirement's content.
[[reqif.content.specifications]]
identifier = "SPEC-SYSTEM"
long_name = "System requirements"
type = "TYPE-SPECIFICATION"

[[reqif.content.specifications.hierarchy]]
identifier = "HIER-ROOT"
object = "REQ-001"

[[reqif.content.specifications.hierarchy.children]]
identifier = "HIER-SESSION"
object = "REQ-002"
is_table_internal = false

# ---------------------------------------------------------------------------
# Relations and relation groups
# ---------------------------------------------------------------------------

# A SpecRelation connects two SpecObjects and is typed by a SpecRelationType.
[[reqif.content.spec_relations]]
identifier = "REL-001"
source = "REQ-001"
target = "REQ-002"
type = "TYPE-TRACE"

# A RelationGroup groups relations between source and target specifications.
[[reqif.content.relation_groups]]
identifier = "GROUP-001"
long_name = "System traceability"
type = "TYPE-TRACE-GROUP"
source_specification = "SPEC-SYSTEM"
target_specification = "SPEC-SYSTEM"
spec_relations = ["REL-001"]
```

The parser should eventually validate identifiers, references, inheritance,
cardinalities, datatype constraints, and the containment/reference rules from
the ReqIF 1.2 model before producing a ReqIF document.

Containment must be expressed through nested TOML tables, not declaration-order
conventions between sibling arrays. The tests in `reqif-toml` parse this example
and check enumeration-literal and attribute-definition ownership.

The static schema in `reqif-core` is checked at compile time. Its marker types
and const `SchemaEdge` declarations check class/role compatibility, not the
contents of user-authored documents. Identifier resolution, occurrence counts,
datatype bounds, and other instance constraints still require runtime validation.
The authoring defaults for omitted `last_change` and enumeration `other_content`,
and the mapping of the document version to the XML header version, remain to be
specified before this draft can be converted into schema-valid ReqIF XML.
