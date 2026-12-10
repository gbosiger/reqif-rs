use std::{error::Error, path::Path};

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
fn report_text_and_snapshot_ids_require_nonempty_lua_strings() {
    let diagnostics = LuaPolicy::new(
        "strict report strings",
        r#"
local function check(field, value, expected)
  local report = {severity = "warning", rule = "check", message = "example"}
  report[field] = value
  local ok, err = pcall(reqif.report, report)
  assert(not ok, field .. " unexpectedly accepted")
  assert(tostring(err):find(expected, 1, true), tostring(err))
end

for _, field in ipairs({"rule", "message", "severity"}) do
  check(field, 7, "report " .. field .. " must be a string")
  check(field, 1.5, "report " .. field .. " must be a string")
  check(field, false, "report " .. field .. " must be a string")
  check(field, nil, "report " .. field .. " must be a string")
  check(field, "", "report " .. field .. " must not be empty")
end
check("subject", {id = 7}, "report id must be a string")
check("related", {{id = 7}}, "report id must be a string")
check("subject", {id = ""}, "report id must not be empty")
check("related", {{id = ""}}, "report id must not be empty")
reqif.report{severity = "error", rule = "007", message = "1.50", subject = reqif.find("REQ-1")}
"#,
    )
    .run(&store())
    .unwrap();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].severity, Severity::Error);
    assert_eq!(diagnostics[0].rule, "007");
    assert_eq!(diagnostics[0].message, "1.50");
    assert_eq!(diagnostics[0].subject.as_deref(), Some("REQ-1"));
}

#[test]
fn report_related_rejects_non_dense_tables_without_adding_diagnostics() {
    let diagnostics = LuaPolicy::new(
        "invalid related arrays",
        r#"
local missing_first = {"REQ-1", "REQ-2", "REL-1"}
missing_first[1] = nil
local missing_inside = {"REQ-1", "REQ-2", "REL-1", "REQ-1"}
missing_inside[2] = nil
local gap_before_end = {"REQ-1", "REQ-2", "REL-1", "REQ-1"}
gap_before_end[3] = nil
local virtual_first = setmetatable({[2] = "REQ-2"}, {__index = {[1] = "REQ-1"}})
local cases = {
  {"first gap", missing_first},
  {"inside gap", missing_inside},
  {"gap before end", gap_before_end},
  {"gap with metatable fallback", virtual_first},
  {"large index", {"REQ-1", [math.maxinteger] = "REQ-2"}},
  {"string index", {["1"] = "REQ-1"}},
  {"mixed map", {"REQ-1", extra = "REQ-2"}},
  {"zero index", {[0] = "REQ-1"}},
  {"negative index", {[-1] = "REQ-1"}},
  {"fractional index", {[1.5] = "REQ-1"}},
}
for _, case in ipairs(cases) do
  local ok, err = pcall(reqif.report, {
    severity = "warning", rule = "check", message = case[1], related = case[2],
  })
  assert(not ok, case[1] .. " unexpectedly accepted")
  assert(tostring(err):find("report related must be a dense array", 1, true), tostring(err))
end
"#,
    )
    .run(&store())
    .unwrap();
    assert!(diagnostics.is_empty());
}

#[test]
fn report_related_preserves_dense_order_empty_arrays_and_string_shorthand() {
    let store = store();
    let diagnostics = LuaPolicy::new(
        "valid related arrays",
        r#"
local related = {}
related[3] = "REQ-2"
related[1] = "REL-1"
related[2] = reqif.find("REQ-1")
reqif.report{severity = "warning", rule = "dense", message = "check", related = related}
reqif.report{severity = "warning", rule = "empty", message = "check", related = {}}
reqif.report{severity = "warning", rule = "single", message = "check", related = "REQ-2"}
"#,
    )
    .run(&store)
    .unwrap();
    let expected = ["REL-1", "REQ-1", "REQ-2"].map(|id| {
        store
            .node(store.find(id).unwrap())
            .unwrap()
            .location()
            .clone()
    });
    assert_eq!(diagnostics.len(), 3);
    assert_eq!(diagnostics[0].related, expected);
    assert!(diagnostics[1].related.is_empty());
    assert_eq!(diagnostics[2].related, expected[2..]);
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
    let store = store();
    let policy = LuaPolicy::new(
        "loop",
        "local sum = 0; for i = 1, 10000 do sum = sum + i end",
    );
    assert!(policy.run(&store).unwrap().is_empty());

    let error = policy
        .with_instruction_limit(5_000)
        .run(&store)
        .unwrap_err();
    assert_eq!(error.script_name(), "loop");
    assert!(error.to_string().contains("instruction limit exceeded"));
}

#[test]
fn handled_instruction_limit_does_not_return_diagnostics() {
    let error = LuaPolicy::new(
        "handled limit",
        r#"
reqif.report{severity = "warning", rule = "partial", message = "partial result"}
local ok = pcall(function()
  local sum = 0
  for i = 1, 10000 do sum = sum + i end
end)
assert(not ok)
"#,
    )
    .with_instruction_limit(5_000)
    .run(&store())
    .unwrap_err();
    assert_eq!(error.script_name(), "handled limit");
    assert!(error.to_string().contains("instruction limit exceeded"));
}

#[test]
fn invalid_limits_are_rejected_before_vm_setup() {
    let store = store();
    let policy = LuaPolicy::new("limits", "return");
    for (limit, expected) in [
        (0, "policy memory limit must be nonzero"),
        (
            isize::MAX as usize + 1,
            "policy memory limit must be at most",
        ),
        (usize::MAX, "policy memory limit must be at most"),
    ] {
        let error = policy
            .clone()
            .with_memory_limit(limit)
            .run(&store)
            .unwrap_err();
        assert_eq!(error.script_name(), "limits");
        assert!(error.to_string().contains(expected), "{error}");
    }

    let error = policy
        .with_memory_limit(1)
        .with_instruction_limit(0)
        .run(&store)
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("policy instruction limit must be nonzero")
    );
}

#[test]
fn upper_limit_settings_preserve_normal_lua_results() {
    let store = store();
    let policy = LuaPolicy::new(
        "valid limits",
        "local ok = pcall(error, 'caught'); assert(not ok)",
    )
    .with_memory_limit(isize::MAX as usize)
    .with_instruction_limit(u32::MAX);
    assert!(policy.run(&store).unwrap().is_empty());

    let error = LuaPolicy::new("ordinary error", "error('uncaught')")
        .with_memory_limit(isize::MAX as usize)
        .with_instruction_limit(u32::MAX)
        .run(&store)
        .unwrap_err();
    assert_eq!(error.script_name(), "ordinary error");
    assert!(error.to_string().contains("uncaught"));
}

#[test]
fn memory_limit_stops_large_allocations() {
    let store = store();
    for (limit, script) in [
        (1, "return"),
        (128 * 1024, "local value = string.rep('x', 1000000)"),
    ] {
        let error = LuaPolicy::new("memory", script)
            .with_memory_limit(limit)
            .run(&store)
            .unwrap_err();
        assert!(
            matches!(
                error.source().and_then(|source| source.downcast_ref()),
                Some(mlua::Error::MemoryError(_))
            ),
            "memory limit {limit}: {error}"
        );
    }
}
