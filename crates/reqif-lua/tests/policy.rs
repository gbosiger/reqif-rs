use std::path::Path;

use reqif_core::{source::LoadedSource, store::Store};
use reqif_lua::{LuaPolicy, Severity};

const DOCUMENT: &str = r#"
[reqif]
datatype = [
  {id = "DT-TEXT", kind = "string"},
  {id = "DT-FLAG", kind = "boolean"},
  {id = "DT-COUNT", kind = "integer", min = 0, max = 10},
  {id = "DT-RATIO", kind = "real", min = 0.0, max = 1.0, accuracy = 2},
  {id = "DT-DATE", kind = "date"},
  {id = "DT-XHTML", kind = "xhtml"},
  {id = "DT-TAGS", kind = "enumeration", specified_values = [
    {id = "TAG-A", key = 1, other_content = "a"},
    {id = "TAG-B", key = 2, other_content = "b"},
  ]},
]
attribute-definition = [
  {id = "AD-TEXT", key = "text", datatype = "DT-TEXT"},
  {id = "AD-FLAG", key = "flag", datatype = "DT-FLAG"},
  {id = "AD-COUNT", key = "count", datatype = "DT-COUNT"},
  {id = "AD-RATIO", key = "ratio", datatype = "DT-RATIO"},
  {id = "AD-DATE", key = "date", datatype = "DT-DATE"},
  {id = "AD-XHTML", key = "rich", datatype = "DT-XHTML"},
  {id = "AD-TAGS", key = "tags", datatype = "DT-TAGS", multi_valued = true},
]
spec-object-type = [{id = "TYPE-REQ", attributes = ["AD-TEXT", "AD-FLAG", "AD-COUNT", "AD-RATIO", "AD-DATE", "AD-XHTML", "AD-TAGS"]}]
spec-relation-type = [{id = "TYPE-LINK"}]
spec-object = [
  {id = "REQ-1", type = "TYPE-REQ", long_name = "First", values = {text = "hello", flag = true, count = 3, ratio = 0.5, date = "2026-09-10T12:00:00Z", rich = "<p>Hello</p>", tags = ["TAG-A", "TAG-B"]}},
  {id = "REQ-2", type = "TYPE-REQ", values = {text = "world"}},
]
spec-relation = [{id = "REL-1", type = "TYPE-LINK", source = "REQ-1", target = "REQ-2"}]
"#;

fn store() -> Store {
    let source = LoadedSource::new("policy.toml".into(), DOCUMENT.into());
    Store::join(vec![reqif_toml::load(source).unwrap()]).unwrap()
}

#[test]
fn queries_objects_types_and_all_value_families_present() {
    let diagnostics = LuaPolicy::new(
        "queries",
        r#"
local objects = reqif.objects("TYPE-REQ")
assert(reqif.api_version == 1)
assert(#objects == 2)
local first = reqif.find("REQ-1")
assert(first.id == "REQ-1" and first.type == "TYPE-REQ" and first.long_name == "First")
assert(#first.alternative_ids == 1)
assert(reqif.value(first, "AD-TEXT") == "hello")
assert(reqif.value(first, "AD-FLAG") == true)
assert(reqif.value("REQ-1", "AD-COUNT") == 3)
assert(reqif.value(first, "AD-RATIO") == 0.5)
assert(reqif.value(first, "AD-DATE") == "2026-09-10T12:00:00Z")
assert(string.find(reqif.value(first, "AD-XHTML"), "Hello", 1, true) ~= nil)
local tags = reqif.value(first, "AD-TAGS")
assert(#tags == 2 and tags[1] == "TAG-A" and tags[2] == "TAG-B")
assert(reqif.value(first, "missing") == nil)
"#,
    )
    .run(&store())
    .unwrap();
    assert!(diagnostics.is_empty());
}

#[test]
fn relations_and_diagnostics_resolve_locations() {
    let diagnostics = LuaPolicy::new(
        "relations",
        r#"
local relations = reqif.relations("TYPE-LINK")
assert(#relations == 1)
assert(relations[1].source == "REQ-1" and relations[1].target == "REQ-2")
assert(#reqif.outgoing("REQ-1") == 1)
assert(#reqif.incoming("REQ-2", "TYPE-LINK") == 1)
reqif.report{
  severity = "warning", rule = "linked", subject = relations[1].target,
  message = "related requirement", related = {"REQ-1", relations[1]},
}
"#,
    )
    .run(&store())
    .unwrap();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].severity, Severity::Warning);
    assert_eq!(diagnostics[0].subject.as_deref(), Some("REQ-2"));
    assert_eq!(
        diagnostics[0].location.as_ref().unwrap().path,
        Path::new("policy.toml")
    );
    assert_eq!(diagnostics[0].related.len(), 2);
}

fn store_with_alternative_ids() -> Store {
    let fragments = [
        (
            "first.toml",
            r#"[reqif]
spec-object-type = [{id = "SOT"}]
spec-object = [{id = "REQ-1", type = "SOT"}]
"#,
        ),
        (
            "second.toml",
            r#"[reqif]
spec-object = [
  {id = "REQ-2", type = "SOT", alternative_id = "REQ-1"},
  {id = "REQ-3", type = "SOT", alternative_id = "ALT-ONLY"},
]
"#,
        ),
    ];
    let resources = fragments
        .into_iter()
        .map(|(path, text)| reqif_toml::load(LoadedSource::new(path.into(), text.into())).unwrap())
        .collect();
    Store::join(resources).unwrap()
}

#[test]
fn alternative_id_collision_keeps_canonical_report_locations() {
    let store = store_with_alternative_ids();
    let location = store.node(store.find("REQ-1").unwrap()).unwrap().location();
    assert_eq!(location.path, Path::new("first.toml"));

    let diagnostics = LuaPolicy::new(
        "canonical locations",
        r#"
local requirement = reqif.find("REQ-1")
assert(requirement.id == "REQ-1")
assert(reqif.find("REQ-2").alternative_ids[1] == "REQ-1")
reqif.report{
  severity = "warning", rule = "canonical", message = "check requirement",
  subject = requirement, related = {"REQ-1"},
}
"#,
    )
    .run(&store)
    .unwrap();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].subject.as_deref(), Some("REQ-1"));
    assert_eq!(diagnostics[0].location.as_ref(), Some(location));
    assert_eq!(diagnostics[0].related, std::slice::from_ref(location));
}

#[test]
fn alternative_id_only_is_unknown_to_identifier_lookups() {
    let store = store_with_alternative_ids();
    LuaPolicy::new(
        "alternative ID is metadata",
        r#"
assert(reqif.find("REQ-3").alternative_ids[1] == "ALT-ONLY")
assert(reqif.find("ALT-ONLY") == nil)
assert(reqif.value("ALT-ONLY", "ATTR") == nil)
"#,
    )
    .run(&store)
    .unwrap();

    for (script, expected) in [
        (r#"reqif.incoming("ALT-ONLY")"#, "unknown ReqIF identifier"),
        (r#"reqif.outgoing("ALT-ONLY")"#, "unknown ReqIF identifier"),
        (
            r#"reqif.report{severity="warning", rule="lookup", message="check", subject="ALT-ONLY"}"#,
            "unknown report identifier",
        ),
        (
            r#"reqif.report{severity="warning", rule="lookup", message="check", related={"ALT-ONLY"}}"#,
            "unknown report identifier",
        ),
    ] {
        let error = LuaPolicy::new("unknown alternative ID", script)
            .run(&store)
            .unwrap_err();
        let message = error.to_string();
        assert!(message.contains(expected) && message.contains("ALT-ONLY"));
    }
}

#[test]
fn malformed_and_unknown_reports_fail_execution() {
    let store = store();
    let malformed = LuaPolicy::new(
        "malformed",
        r#"reqif.report{severity = "notice", rule = "x", message = "bad"}"#,
    )
    .run(&store)
    .unwrap_err();
    assert!(malformed.to_string().contains("report severity"));

    let unknown = LuaPolicy::new(
        "unknown",
        r#"reqif.report{severity = "error", rule = "x", message = "bad", subject = "NOPE"}"#,
    )
    .run(&store)
    .unwrap_err();
    assert!(unknown.to_string().contains("unknown report identifier"));

    let extra = LuaPolicy::new(
        "extra",
        r#"reqif.report{severity = "error", rule = "x", message = "bad", typo = true}"#,
    )
    .run(&store)
    .unwrap_err();
    assert!(extra.to_string().contains("unknown report field"));
}

#[test]
fn sandbox_denies_unsafe_libraries() {
    LuaPolicy::new(
        "sandbox",
        r#"
assert(io == nil and os == nil and package == nil and debug == nil)
assert(require == nil and load == nil and dofile == nil and loadfile == nil)
assert(print == nil)
"#,
    )
    .run(&store())
    .unwrap();
}

#[test]
fn instruction_limit_stops_loops() {
    let error = LuaPolicy::new("loop", "while true do end")
        .with_instruction_limit(5_000)
        .run(&store())
        .unwrap_err();
    assert!(error.to_string().contains("instruction limit exceeded"));
}

#[test]
fn memory_limit_stops_large_allocations() {
    let error = LuaPolicy::new("memory", "local value = string.rep('x', 1000000)")
        .with_memory_limit(128 * 1024)
        .run(&store())
        .unwrap_err();
    assert!(error.to_string().contains("memory"));
}
