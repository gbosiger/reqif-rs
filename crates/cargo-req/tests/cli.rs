use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

use reqif_core::{
    model::kinds::{ReqIfAssociationKind as R, ReqIfAttributeKind as A, ReqIfNodeKind as K},
    source::LoadedSource,
    store::Store,
};
use tempfile::TempDir;

const HEADER: &str = r#"
[reqif.header]
identifier = "DOC"
creation_time = "2026-09-07T00:00:00Z"
reqif_tool_id = "test"
reqif_version = "1.2"
source_tool_id = "test"
title = "CLI test"
"#;

fn cli(cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-req"))
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap()
}

fn success(output: &Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn failure(output: &Output, expected: &str) {
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(expected),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn project(metadata: &str) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("Cargo.toml"),
        format!("[workspace]\nmembers = []\n{metadata}\n"),
    )
    .unwrap();
    fs::write(dir.path().join("header.toml"), HEADER).unwrap();
    dir
}

#[test]
fn explicit_inputs_override_metadata_and_work_without_a_project() {
    let dir = project("[workspace.metadata.req]\nfiles = 42");
    let output = cli(
        dir.path(),
        &["--input", "header.toml", "check", "--jobs", "2"],
    );
    assert!(success(&output).contains("1 resource(s)"));
    fs::remove_file(dir.path().join("Cargo.toml")).unwrap();
    success(&cli(
        dir.path(),
        &["req", "--jobs", "1", "check", "--input", "header.toml"],
    ));
    failure(
        &cli(dir.path(), &["check", "req", "--input", "header.toml"]),
        "unexpected argument",
    );
}

#[test]
fn yaml_and_markdown_inputs_are_dispatched_and_marker_free_markdown_is_omitted() {
    let dir = project("");
    let yaml = r#"reqif:
  datatype:
    - id: DT
      kind: string
  spec-object-type:
    - id: TYPE
  spec-object:
    - id: YAML-REQ
      type: TYPE
"#;
    fs::write(dir.path().join("requirements.yaml"), yaml).unwrap();
    fs::write(
        dir.path().join("requirements.yml"),
        yaml.replace("YAML-REQ", "YML-REQ"),
    )
    .unwrap();
    fs::write(
        dir.path().join("requirements.md"),
        "```{reqif-spec}\nid: MD-REQ\ntype: TYPE\n```\n",
    )
    .unwrap();
    fs::write(dir.path().join("notes.md"), "# Notes\n\nNo ReqIF fences.\n").unwrap();

    let output = success(&cli(
        dir.path(),
        &[
            "check",
            "--input",
            "requirements.yaml",
            "--input",
            "requirements.md",
            "--input",
            "notes.md",
        ],
    ));
    assert!(output.contains("2 resource(s)"), "{output}");
    assert!(output.contains("2 requirement object(s)"), "{output}");

    let output = success(&cli(dir.path(), &["check", "--input", "requirements.yml"]));
    assert!(output.contains("1 resource(s)"), "{output}");
    assert!(output.contains("1 requirement object(s)"), "{output}");

    fs::write(
        dir.path().join("Cargo.toml"),
        "[workspace]\nmembers = []\n[workspace.metadata.req]\nfiles = [\"requirements.yaml\", \"requirements.md\", \"notes.md\"]\nsource-hierarchy = true\n",
    )
    .unwrap();
    let xml = success(&cli(dir.path(), &["export"]));
    let store = Store::join(vec![
        reqif_xml::load(LoadedSource::new("formats.xml".into(), xml)).unwrap(),
    ])
    .unwrap();
    for (path, expected_type) in [
        ("requirements.yaml", "REQIF-SOURCE-YAML-TYPE"),
        ("requirements.md", "REQIF-SOURCE-MARKDOWN-TYPE"),
    ] {
        let resource = store
            .of_kind(K::SpecObject)
            .find(|(_, node)| node.string(A::LongName) == Some(path))
            .unwrap()
            .1;
        let resource_type = store.node(resource.reference(R::Type).unwrap()).unwrap();
        assert_eq!(resource_type.string(A::Identifier), Some(expected_type));
    }
}

#[test]
fn compact_formats_share_model_types_values_and_diagnostics() {
    let dir = project("");
    let schema = r#"
[reqif]
datatype = [{id = "DT", kind = "string"}]
attribute-definition = [{id = "AD", key = "text", datatype = "DT"}]
spec-object-type = [{id = "TYPE", attributes = ["AD"]}]
spec-relation-type = [{id = "TRACE"}]
"#;
    fs::write(dir.path().join("types.toml"), schema).unwrap();
    fs::write(
        dir.path().join("trace.rs"),
        "/// ```reqif-relation\n/// id = 'TRACE-1'\n/// type = 'TRACE'\n/// source = 'YAML-REQ'\n/// target = 'MD-REQ'\n/// ```\nfn trace() {}\n",
    )
    .unwrap();
    let fixtures = [
        (
            "object.toml",
            "TOML-REQ",
            "[reqif]\nspec-object = [{id = 'TOML-REQ', type = 'TYPE', values = {text = 'Café'}}]\n",
            "reqif-source:object.toml#L2:C16",
        ),
        (
            "object.yaml",
            "YAML-REQ",
            "reqif:\n  spec-object:\n    - id: YAML-REQ\n      type: TYPE\n      values: {text: 'Café'}\n",
            "reqif-source:object.yaml#L3:C7",
        ),
        (
            "object.md",
            "MD-REQ",
            "# Café\n\n```{reqif-spec}\nid: MD-REQ\ntype: TYPE\nvalues: {text: 'Café'}\n```\n",
            "reqif-source:object.md#L4:C1",
        ),
        (
            "object.rs",
            "RUST-REQ",
            "/// ```reqif-spec\n/// id = 'RUST-REQ'\n/// type = 'TYPE'\n/// values = {text = 'Café'}\n/// ```\nfn requirement() {}\n",
            "reqif-rust:requirement",
        ),
    ];
    let mut args = vec!["export", "--input", "types.toml", "--input", "trace.rs"];
    for (name, _, source, _) in fixtures {
        fs::write(dir.path().join(name), source).unwrap();
        args.extend(["--input", name]);
    }
    args.extend(["--jobs", "1"]);
    let xml = success(&cli(dir.path(), &args));
    *args.last_mut().unwrap() = "4";
    assert_eq!(xml, success(&cli(dir.path(), &args)));
    let store = Store::join(vec![
        reqif_xml::load(LoadedSource::new("mixed.reqif".into(), xml)).unwrap(),
    ])
    .unwrap();
    assert_eq!(store.of_kind(K::SpecObject).count(), fixtures.len());
    assert_eq!(store.of_kind(K::SpecRelation).count(), 1);
    let relation = store.node(store.find("TRACE-1").unwrap()).unwrap();
    assert_eq!(relation.reference(R::Type), store.find("TRACE"));
    assert_eq!(relation.reference(R::Source), store.find("YAML-REQ"));
    assert_eq!(relation.reference(R::Target), store.find("MD-REQ"));
    for (name, id, source, locator) in fixtures {
        let object = store.node(store.find(id).unwrap()).unwrap();
        assert_eq!(object.reference(R::Type), store.find("TYPE"));
        let alternative_id = object
            .children()
            .iter()
            .find(|child| child.role == R::AlternativeId)
            .unwrap();
        assert_eq!(
            store
                .node(alternative_id.node)
                .unwrap()
                .string(A::Identifier),
            Some(locator),
            "{name}"
        );
        let child = object
            .children()
            .iter()
            .find(|c| c.role == R::Values)
            .unwrap();
        let value = store.node(child.node).unwrap();
        assert_eq!(value.kind(), K::AttributeValueString);
        assert_eq!(value.reference(R::Definition), store.find("AD"));
        assert_eq!(value.string(A::TheValue), Some("Café"));

        let invalid = source.replace("text", "unknown");
        fs::write(dir.path().join(name), &invalid).unwrap();
        let output = cli(
            dir.path(),
            &["check", "--input", "types.toml", "--input", name],
        );
        let value_start = invalid.rfind("'Café'").unwrap();
        let value_end = value_start + "'Café'".len();
        failure(&output, &format!("{name}:{value_start}..{value_end}"));
        failure(&output, "unknown attribute key \"unknown\"");
    }
}

#[test]
fn lua_subcommand_runs_explicit_script_and_skips_metadata_policies() {
    let dir =
        project("[workspace.metadata.req]\nfiles = [\"header.toml\"]\npolicies = [\"fail.lua\"]");
    fs::write(
        dir.path().join("fail.lua"),
        r#"reqif.report{severity = "error", rule = "configured", message = "must not run"}"#,
    )
    .unwrap();
    fs::write(dir.path().join("query.lua"), r#"print(#reqif.objects())"#).unwrap();

    failure(&cli(dir.path(), &["check"]), "error[configured]");
    let output = cli(dir.path(), &["lua", "query.lua"]);
    assert_eq!(success(&output).trim(), "0");

    fs::remove_file(dir.path().join("Cargo.toml")).unwrap();
    let output = cli(dir.path(), &["--input", "header.toml", "lua", "query.lua"]);
    assert_eq!(success(&output).trim(), "0");
}

#[test]
fn s_core_demo_enforces_its_policy_only_for_its_root() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/s-core-demo");
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = [\"score\", \"other\"]\nresolver = \"3\"\n",
    )
    .unwrap();
    for (name, metadata) in [
        (
            "score",
            fs::read_to_string(demo.join("Cargo.toml"))
                .unwrap()
                .split_once("[package.metadata.req]")
                .unwrap()
                .1
                .to_owned(),
        ),
        (
            "other",
            "\nroot = true\nfiles = [\"document.toml\"]\n".into(),
        ),
    ] {
        fs::create_dir_all(root.join(name).join("src")).unwrap();
        fs::write(
            root.join(name).join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[package.metadata.req]{metadata}"),
        )
        .unwrap();
    }
    let score = root.join("score");
    fs::create_dir(score.join("generated")).unwrap();
    for file in [
        "document.toml",
        "requirements.toml",
        "generated/profile.toml",
        "generated/policy.json",
        "generated/rules.toml",
        "policy.lua",
        "src/lib.rs",
    ] {
        fs::copy(demo.join(file), score.join(file)).unwrap();
    }
    fs::write(root.join("other/src/lib.rs"), "").unwrap();
    fs::write(root.join("other/document.toml"), HEADER).unwrap();
    let check = ["--package", "score", "check"];
    let lua = [
        "--package",
        "score",
        "lua",
        "score/policy.lua",
        "--data",
        "score/generated/policy.json",
    ];
    assert!(success(&cli(root, &check)).contains("1 declarative policy file(s)"));
    success(&cli(root, &lua));

    let source = score.join("src/lib.rs");
    let original = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        original.replace("safety = \"QM\"", "safety = \"UNRECOGNIZED\""),
    )
    .unwrap();
    let output = cli(root, &check);
    failure(&output, "declarative policy validation failed");
    failure(
        &cli(root, &lua),
        "error[s-core.option.safety] tool_req__resource_loader",
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.lines().any(|line| {
            line.contains(&format!("{}:", source.display()))
                && line.contains("error[s-core.option.safety.tool_req] tool_req__resource_loader")
                && line.contains("^(QM|ASIL_B)$")
        }),
        "{stderr}"
    );
    success(&cli(root, &["--package", "other", "check"]));

    fs::write(&source, original).unwrap();
    let data = score.join("generated/policy.json");
    let mut policy: serde_json::Value = serde_json::from_slice(&fs::read(&data).unwrap()).unwrap();
    policy["graph_checks"]["workproduct_aspice_40"]["unexpected"] = true.into();
    fs::write(&data, serde_json::to_vec(&policy).unwrap()).unwrap();
    failure(
        &cli(root, &lua),
        "S-Core policy configuration: graph_checks.workproduct_aspice_40: unsupported field unexpected",
    );
    policy["graph_checks"] = serde_json::json!([]);
    fs::write(&data, serde_json::to_vec(&policy).unwrap()).unwrap();
    failure(
        &cli(root, &lua),
        "S-Core policy configuration: graph_checks must be an object",
    );
    success(&cli(root, &check));
}

#[test]
fn declarative_demo_agrees_with_lua_and_blocks_stale_index_refresh() {
    let dir = project(
        r#"[workspace.metadata.req]
files = ["document.toml", "requirements.toml"]
policies = [{ rules = "rules.toml" }]"#,
    );
    let root = dir.path();
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lua-policy-demo");
    for file in [
        "document.toml",
        "requirements.toml",
        "policy.lua",
        "rules.toml",
    ] {
        fs::copy(demo.join(file), root.join(file)).unwrap();
    }
    let check = ["check"];
    let lua = ["lua", "policy.lua"];
    assert!(success(&cli(root, &check)).contains("1 declarative policy file(s)"));
    success(&cli(root, &lua));
    let index = ["index", "--output", "requirements.sqlite"];
    success(&cli(root, &index));
    let snapshot = root.join("requirements.sqlite");
    let original = fs::read(&snapshot).unwrap();
    let requirements = root.join("requirements.toml");
    let valid = fs::read_to_string(&requirements).unwrap();
    let (front, remaining) = valid.split_once("spec-relation =").unwrap();
    let (_, back) = remaining.split_once("specification =").unwrap();

    for (invalid, rule) in [
        (
            valid.replace(", values = {status = \"valid\"}", ""),
            "requirement.valid-status",
        ),
        (
            valid.replace("status = \"valid\"", "status = \"draft\""),
            "requirement.valid-status",
        ),
        (
            format!("{front}specification ={back}"),
            "requirement.verification",
        ),
    ] {
        fs::write(&requirements, invalid).unwrap();
        let expected = format!("error[{rule}] REQ-LUA-001:");
        let declarative = cli(root, &check);
        failure(&declarative, &expected);
        failure(&cli(root, &lua), &expected);
        let stderr = String::from_utf8_lossy(&declarative.stderr);
        assert!(
            stderr
                .lines()
                .any(|line| line.contains("requirements.toml:") && line.contains(&expected))
        );
        failure(&cli(root, &index), &expected);
        assert_eq!(fs::read(&snapshot).unwrap(), original);
    }
}

#[test]
fn declarative_counts_deduplicate_eligible_objects_and_reject_bad_configuration() {
    let dir = project(
        r#"[workspace.metadata.req]
files = ["graph.toml"]
policies = [{ rules = "graph-rules.toml" }]"#,
    );
    let root = dir.path();
    let graph = r#"
[reqif]
datatype = [{id = "TEXT", kind = "string"}]
attribute-definition = [{id = "AD-STATUS", key = "status", datatype = "TEXT"}]
spec-object-type = [{id = "REQ-TYPE", attributes = ["AD-STATUS"]},
                    {id = "TEST-TYPE"}, {id = "INSPECTION-TYPE"}, {id = "OTHER-TYPE"}]
spec-relation-type = [{id = "VERIFIES"}, {id = "REFERENCES"}]
spec-object = [{id = "REQ", type = "REQ-TYPE"}, {id = "TEST", type = "TEST-TYPE"},
               {id = "INSPECTION", type = "INSPECTION-TYPE"}, {id = "OTHER", type = "OTHER-TYPE"}]
spec-relation = [
    {id = "R1", type = "VERIFIES", source = "TEST", target = "REQ"},
    {id = "R2", type = "VERIFIES", source = "TEST", target = "REQ"},
    {id = "R3", type = "VERIFIES", source = "OTHER", target = "REQ"},
    {id = "R4", type = "REFERENCES", source = "INSPECTION", target = "REQ"},
]
"#;
    let rule = r#"
[[rule]]
id = "verification-count"
object_type = "REQ-TYPE"
require = { incoming = "VERIFIES", related_types = ["TEST-TYPE", "INSPECTION-TYPE"], min = 1, max = 1 }
"#;
    let input = root.join("graph.toml");
    let policy = root.join("graph-rules.toml");
    fs::write(&input, graph).unwrap();
    fs::write(&policy, rule).unwrap();
    success(&cli(root, &["check"]));
    fs::write(
        &input,
        graph.replace("R4\", type = \"REFERENCES", "R4\", type = \"VERIFIES"),
    )
    .unwrap();
    let result = cli(root, &["check"]);
    failure(
        &result,
        "expected exactly 1 distinct eligible related objects; found 2",
    );
    assert_eq!(
        String::from_utf8_lossy(&result.stderr)
            .matches("related: ")
            .count(),
        2
    );
    fs::write(&policy, rule.replace(", max = 1", "")).unwrap();
    success(&cli(root, &["check"]));
    fs::write(
        &policy,
        rule.replace(
            "id = \"verification-count\"",
            "id = \"verification-count\"\nseverity = \"warning\"",
        ),
    )
    .unwrap();
    let result = cli(root, &["check"]);
    success(&result);
    assert!(String::from_utf8_lossy(&result.stderr).contains("warning[verification-count] REQ:"));

    for (bad, expected) in [
        (rule.replace("REQ-TYPE", "MISSING"), "not a SpecObjectType"),
        (
            rule.replace("VERIFIES", "MISSING"),
            "not a SpecRelationType",
        ),
        (
            rule.replace("INSPECTION-TYPE", "MISSING"),
            "not a SpecObjectType",
        ),
        (
            rule.replace("min = 1, max = 1", "min = 2, max = 1"),
            "min no greater than max",
        ),
        (
            r#"[[rule]]
id = "status"
object_type = "REQ-TYPE"
require = { attribute = "MISSING" }"#
                .to_owned(),
            "attribute \"MISSING\" is not owned",
        ),
    ] {
        fs::write(&policy, bad).unwrap();
        failure(&cli(root, &["check"]), expected);
    }
}

#[test]
fn metadata_policy_receives_only_its_configured_json_data() {
    let dir = project(
        r#"[workspace.metadata.req]
files = ["header.toml"]
policies = ["plain.lua", { script = "policy.lua", data = "policy.json" }]"#,
    );
    let root = dir.path();
    fs::write(root.join("plain.lua"), "assert(reqif.data == nil)").unwrap();
    fs::write(
        root.join("policy.lua"),
        r#"
assert(io == nil and loadfile == nil)
assert(reqif.regex("^Q.")(reqif.data.allowed[1]))
assert(getmetatable(reqif.data.allowed) == "json-array")
assert(getmetatable(reqif.data) == nil)
assert(reqif.data.enabled == false and reqif.data.limit == 0)
"#,
    )
    .unwrap();
    let data = root.join("policy.json");
    let valid_json = r#"{"allowed":["QM"],"enabled":false,"limit":0}"#;
    fs::write(&data, valid_json).unwrap();
    assert!(success(&cli(root, &["check"])).contains("2 Lua policy script(s)"));
    failure(
        &cli(root, &["export", "--output", "policy.json"]),
        "aliases input",
    );
    assert_eq!(fs::read_to_string(&data).unwrap(), valid_json);
    fs::write(&data, "invalid JSON").unwrap();
    failure(&cli(root, &["check"]), "policy.json");
    success(&cli(root, &["--input", "header.toml", "check"]));
}

#[test]
fn metadata_lua_policies_run_after_join_and_before_export() {
    let dir =
        project("[workspace.metadata.req]\nfiles = [\"header.toml\"]\npolicies = [\"pass.lua\"]");
    fs::write(
        dir.path().join("pass.lua"),
        r#"assert(reqif.find("DOC").kind == "header")"#,
    )
    .unwrap();
    let output = success(&cli(dir.path(), &["check"]));
    assert!(output.contains("1 resource(s)"));
    assert!(output.contains("1 Lua policy script(s)"));
    assert!(success(&cli(dir.path(), &["export"])).contains("REQ-IF"));

    fs::write(
        dir.path().join("pass.lua"),
        r#"reqif.report{severity = "error", rule = "blocked", message = "export blocked"}"#,
    )
    .unwrap();
    let output = cli(dir.path(), &["export"]);
    failure(&output, "error[blocked]");
    assert!(output.stdout.is_empty());
    fs::write(dir.path().join("output.reqif"), "unchanged").unwrap();
    failure(
        &cli(dir.path(), &["export", "--output", "output.reqif"]),
        "error[blocked]",
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("output.reqif")).unwrap(),
        "unchanged"
    );
}

#[test]
fn workspace_root_and_include_policies_run_in_order() {
    let dir = project("");
    fs::write(
        dir.path().join("Cargo.toml"),
        r#"
[workspace]
members = ["app", "shared"]
resolver = "2"
[workspace.metadata.req]
policies = ["workspace.lua"]
"#,
    )
    .unwrap();
    for (name, metadata) in [
        (
            "app",
            "root = true\nfiles = [\"document.toml\"]\npolicies = [\"app.lua\"]\nincludes = [\"shared\"]",
        ),
        ("shared", "policies = [\"shared.lua\"]"),
    ] {
        fs::create_dir(dir.path().join(name)).unwrap();
        fs::write(
            dir.path().join(name).join("Cargo.toml"),
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n[lib]\npath = \"lib.rs\"\n[package.metadata.req]\n{metadata}\n"
            ),
        )
        .unwrap();
        fs::write(dir.path().join(name).join("lib.rs"), "").unwrap();
    }
    fs::write(dir.path().join("app/document.toml"), HEADER).unwrap();
    for (path, rule) in [
        ("workspace.lua", "workspace"),
        ("app/app.lua", "app"),
        ("shared/shared.lua", "shared"),
    ] {
        fs::write(
            dir.path().join(path),
            format!(
                "reqif.report{{severity = \"warning\", rule = \"{rule}\", message = \"ordered\"}}"
            ),
        )
        .unwrap();
    }

    let output = cli(dir.path(), &["--package", "app", "check"]);
    let stdout = success(&output);
    assert!(stdout.contains("3 Lua policy script(s)"));
    let stderr = String::from_utf8(output.stderr).unwrap();
    let workspace = stderr.find("warning[workspace]").unwrap();
    let app = stderr.find("warning[app]").unwrap();
    let shared = stderr.find("warning[shared]").unwrap();
    assert!(workspace < app && app < shared);
}

#[test]
fn metadata_workspace_exports_cross_package_relation_and_preserves_output_on_policy_error() {
    let dir = project("");
    let workspace = dir.path().canonicalize().unwrap();
    let root = workspace.as_path();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = [\"app\", \"shared\"]\nresolver = \"2\"\n",
    )
    .unwrap();
    for (name, metadata) in [
        (
            "app",
            "root = true\nfiles = [\"requirements.toml\"]\nincludes = [\"shared\"]",
        ),
        (
            "shared",
            "files = [\"requirements.toml\"]\npolicies = [\"trace.lua\"]",
        ),
    ] {
        let package = root.join(name);
        fs::create_dir(&package).unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n[lib]\npath = \"lib.rs\"\n[package.metadata.req]\n{metadata}\n"
            ),
        )
        .unwrap();
        fs::write(package.join("lib.rs"), "").unwrap();
    }
    fs::write(
        root.join("app/requirements.toml"),
        format!(
            r#"{HEADER}
[[reqif.spec-object-type]]
id = "SOT-REQ"

[[reqif.spec-relation-type]]
id = "SRT-REFINES"

[[reqif.spec-object]]
id = "REQ-APP"
type = "SOT-REQ"
"#
        ),
    )
    .unwrap();
    fs::write(
        root.join("shared/requirements.toml"),
        r#"[[reqif.spec-object]]
id = "REQ-SHARED"
type = "SOT-REQ"

[[reqif.spec-relation]]
id = "REL-REFINES"
type = "SRT-REFINES"
source = "REQ-SHARED"
target = "REQ-APP"
"#,
    )
    .unwrap();

    let policy = root.join("shared/trace.lua");
    let trace_check = r#"
local refinements = reqif.outgoing("REQ-SHARED", "SRT-REFINES")
assert(#refinements == 1 and refinements[1].target == "REQ-APP")
"#;
    fs::write(&policy, trace_check).unwrap();
    let check = success(&cli(root, &["--package", "app", "check"]));
    assert!(
        check.contains("2 resource(s): 2 requirement object(s)"),
        "{check}"
    );
    assert!(check.contains("1 Lua policy script(s)"), "{check}");

    let export = ["--package", "app", "export", "--output", "product.reqif"];
    success(&cli(root, &export));
    let output_path = root.join("product.reqif");
    let xml = fs::read_to_string(&output_path).unwrap();
    let store = Store::join(vec![
        reqif_xml::load(LoadedSource::new("product.reqif".into(), xml.clone())).unwrap(),
    ])
    .unwrap();
    assert_eq!(store.of_kind(K::SpecObject).count(), 2);
    assert_eq!(store.of_kind(K::SpecRelation).count(), 1);
    let relation = store.node(store.find("REL-REFINES").unwrap()).unwrap();
    for (role, kind, id) in [
        (R::Type, K::SpecRelationType, "SRT-REFINES"),
        (R::Source, K::SpecObject, "REQ-SHARED"),
        (R::Target, K::SpecObject, "REQ-APP"),
    ] {
        let referenced = relation.reference(role).unwrap();
        assert_eq!(Some(referenced), store.find(id), "{role:?}");
        assert_eq!(store.node(referenced).unwrap().kind(), kind, "{id}");
    }

    // A write before policy failure would now change the file.
    let app = root.join("app/requirements.toml");
    let edited = fs::read_to_string(&app)
        .unwrap()
        .replace("title = \"CLI test\"", "title = \"Edited product\"");
    assert!(edited.contains("title = \"Edited product\""));
    fs::write(&app, edited).unwrap();
    fs::write(
        &policy,
        format!(
            r#"{trace_check}
reqif.report{{
  severity = "error", rule = "trace-review", subject = refinements[1].id,
  message = "cross-package refinement requires approval"
}}
"#
        ),
    )
    .unwrap();
    let failed = cli(root, &export);
    failure(&failed, "Lua policy validation failed");
    let stderr = String::from_utf8(failed.stderr).unwrap();
    let location = format!(
        "{}: {}:",
        policy.display(),
        root.join("shared/requirements.toml").display()
    );
    assert!(
        stderr
            .lines()
            .filter_map(|line| line.strip_prefix(&location))
            .filter_map(|located| located.split_once(": "))
            .any(|(_, message)| message
                == "error[trace-review] REL-REFINES: cross-package refinement requires approval"),
        "{stderr}"
    );
    assert_eq!(fs::read(output_path).unwrap(), xml.as_bytes());
}

#[test]
fn clap_rejects_zero_jobs_and_unknown_formats() {
    let dir = project("");
    let output = cli(dir.path(), &["check", "--jobs", "0"]);
    assert_eq!(output.status.code(), Some(2));
    failure(&output, "invalid value");
    failure(
        &cli(dir.path(), &["export", "--format", "json"]),
        "invalid value",
    );
}

#[test]
fn conflicting_selectors_are_usage_errors_on_either_side_of_subcommand() {
    let dir = project("");
    let input = ["--input", "header.toml"].as_slice();
    let package = ["--package", "app"].as_slice();
    let workspace = ["--workspace"].as_slice();
    for (left, right) in [(input, package), (input, workspace), (package, workspace)] {
        for args in [
            [left, right, &["check"]].concat(),
            [&["check"], left, right].concat(),
            [left, &["check"], right].concat(),
            [right, &["check"], left].concat(),
        ] {
            let output = cli(dir.path(), &args);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
            assert!(
                stderr.contains("cannot be used with")
                    && stderr.contains(left[0])
                    && stderr.contains(right[0]),
                "{args:?}: {stderr}"
            );
        }
    }
}

#[test]
fn repeated_inputs_keep_order_across_subcommand() {
    let dir = project("");
    fs::write(dir.path().join("z.toml"), datatype("DT-Z")).unwrap();
    fs::write(dir.path().join("a.toml"), datatype("DT-A")).unwrap();
    let xml = success(&cli(
        dir.path(),
        &[
            "--input",
            "header.toml",
            "--input",
            "z.toml",
            "export",
            "--input",
            "a.toml",
        ],
    ));
    assert!(xml.find("IDENTIFIER=\"DT-Z\"").unwrap() < xml.find("IDENTIFIER=\"DT-A\"").unwrap());
}

#[test]
fn repeated_packages_keep_order_across_subcommand() {
    let dir = multi_root_export_project();
    let output = success(&cli(
        dir.path(),
        &["--package", "second", "check", "-p", "first"],
    ));
    assert!(output.find("Checked second (").unwrap() < output.find("Checked first (").unwrap());
}

#[test]
fn malformed_empty_missing_and_unknown_inputs_fail() {
    for metadata in [
        "[workspace.metadata]\nreq = 42",
        "[workspace.metadata.req]\nfiles = 42",
        "[workspace.metadata.req]\nfiles = [42]",
        "[workspace.metadata.req]\nfiles = [\"\"]",
        "[workspace.metadata.req]\nfiles = [\"header.toml\"]\npolicies = 42",
        "[workspace.metadata.req]\nfiles = [\"header.toml\"]\npolicies = [42]",
        "[workspace.metadata.req]\nfiles = [\"header.toml\"]\npolicies = [\"\"]",
        "[workspace.metadata.req]\nfile = []",
        "[workspace.metadata.req]\nsources = \"true\"",
        "[workspace.metadata.req]\nsource-hierarchy = \"true\"",
        "[workspace.metadata.req]\nsources = true\nfiles = 42",
        "[workspace.metadata.req]",
        "[workspace.metadata.req]\nsources = false",
    ] {
        let dir = project(metadata);
        failure(&cli(dir.path(), &["check"]), "metadata.req");
    }
    for metadata in ["", "[workspace.metadata.req]\nfiles = []"] {
        let dir = project(metadata);
        failure(&cli(dir.path(), &["check"]), "no requirement resources");
    }
    let dir = project("[workspace.metadata.req]\nfiles = [\"missing.toml\"]");
    failure(&cli(dir.path(), &["check"]), "missing.toml");
    fs::write(dir.path().join("unknown.txt"), HEADER).unwrap();
    failure(
        &cli(dir.path(), &["check", "--input", "unknown.txt"]),
        "unknown resource extension",
    );
    fs::create_dir(dir.path().join("directory.toml")).unwrap();
    failure(
        &cli(dir.path(), &["check", "--input", "directory.toml"]),
        "directory.toml",
    );
}

#[test]
fn source_hierarchy_includes_structural_toml_objects() {
    let dir =
        project("[workspace.metadata.req]\nfiles = [\"legacy.toml\"]\nsource-hierarchy = true");
    fs::write(
        dir.path().join("legacy.toml"),
        format!(
            r#"{HEADER}
[[reqif.content.spec_types.spec_object_types]]
identifier = "TYPE"
last_change = "2026-09-08T00:00:00Z"

[[reqif.content.spec_objects]]
identifier = "LEGACY-REQ"
last_change = "2026-09-08T00:00:00Z"
type = "TYPE"
"#
        ),
    )
    .unwrap();
    let output = success(&cli(dir.path(), &["check"]));
    assert!(output.contains("3 requirement object(s)"), "{output}");
    let xml = success(&cli(dir.path(), &["export"]));
    let store = Store::join(vec![
        reqif_xml::load(LoadedSource::new("legacy.xml".into(), xml)).unwrap(),
    ])
    .unwrap();
    assert!(store.find("LEGACY-REQ").is_some());
    assert_eq!(store.of_kind(K::SpecHierarchy).count(), 3);
}

#[test]
fn source_hierarchy_omits_marker_free_rust_in_either_file_order() {
    let dir = project("");
    let manifest = |files: &str| {
        fs::write(
            dir.path().join("Cargo.toml"),
            format!("[workspace]\n[workspace.metadata.req]\nfiles = [{files}]\nsource-hierarchy = true\n"),
        )
        .unwrap();
    };
    fs::write(
        dir.path().join("ordinary.rs"),
        "#[derive(Debug)] struct Foo;",
    )
    .unwrap();
    fs::write(
        dir.path().join("doc.toml"),
        r#"[reqif]
spec-object-type = [{id = "TYPE"}]
spec-object = [{id = "REQ", type = "TYPE"}]
"#,
    )
    .unwrap();

    manifest(r#""ordinary.rs", "doc.toml""#);
    let first = cli(dir.path(), &["check"]);
    assert!(success(&first).contains("1 resource(s)"), "{first:?}");
    let first_xml = success(&cli(dir.path(), &["export"]));
    manifest(r#""doc.toml", "ordinary.rs""#);
    let last = cli(dir.path(), &["check"]);
    assert_eq!(success(&first), success(&last));
    assert_eq!(first_xml, success(&cli(dir.path(), &["export"])));
    let store = Store::join(vec![
        reqif_xml::load(LoadedSource::new(
            "source-hierarchy.reqif".into(),
            first_xml,
        ))
        .unwrap(),
    ])
    .unwrap();
    assert_eq!(store.of_kind(K::Specification).count(), 1);
    assert_eq!(store.of_kind(K::SpecHierarchy).count(), 3);
}

#[test]
fn source_hierarchy_requires_resources_beyond_marker_free_rust() {
    let dir =
        project("[workspace.metadata.req]\nfiles = [\"ordinary.rs\"]\nsource-hierarchy = true");
    for rust in ["struct Foo;", "#[derive(Debug)] struct Foo;"] {
        fs::write(dir.path().join("ordinary.rs"), rust).unwrap();
        let output = cli(dir.path(), &["check"]);
        failure(
            &output,
            "source hierarchy requires at least one loaded resource",
        );
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn discovery_orders_workspace_then_sorted_members_and_deduplicates() {
    let dir = project("");
    fs::write(
        dir.path().join("Cargo.toml"),
        r#"
[workspace]
members = ["z", "a"]
exclude = ["dep"]
resolver = "2"
[workspace.metadata.req]
files = ["header.toml", "workspace.toml", "./header.toml"]
"#,
    )
    .unwrap();
    for name in ["z", "a", "dep"] {
        fs::create_dir(dir.path().join(name)).unwrap();
        fs::write(dir.path().join(name).join("lib.rs"), "").unwrap();
        let metadata = if name == "dep" {
            "files = 42"
        } else {
            "files = [\"second.toml\", \"first.toml\", \"../header.toml\"]"
        };
        let dependency = if name == "a" {
            "[dependencies]\ndep = { path = \"../dep\" }"
        } else {
            ""
        };
        fs::write(dir.path().join(name).join("Cargo.toml"), format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n[lib]\npath = \"lib.rs\"\n[package.metadata.req]\n{metadata}\n{dependency}\n")).unwrap();
        for file in ["second", "first"] {
            fs::write(
                dir.path().join(name).join(format!("{file}.toml")),
                datatype(&format!("{name}-{file}")),
            )
            .unwrap();
        }
    }
    fs::write(dir.path().join("workspace.toml"), datatype("workspace")).unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let manifest = dir.path().join("Cargo.toml");
    let xml = success(&cli(
        elsewhere.path(),
        &[
            "--manifest-path",
            manifest.to_str().unwrap(),
            "export",
            "--jobs",
            "2",
        ],
    ));
    let names = ["workspace", "a-second", "a-first", "z-second", "z-first"];
    let positions: Vec<_> = names
        .iter()
        .map(|name| xml.find(&format!("IDENTIFIER=\"{name}\"")).unwrap())
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    let output = cli(dir.path(), &["check"]);
    assert!(success(&output).contains("6 resource(s)"));
}

fn datatype(id: &str) -> String {
    format!(
        "[[reqif.content.datatypes.string]]\nidentifier = \"{id}\"\nlast_change = \"2026-09-07T00:00:00Z\"\nmax_length = 100\n"
    )
}

#[test]
fn marker_free_sources_are_parsed_but_not_counted_as_resources() {
    for (metadata, count) in [
        ("", 1),
        ("[package.metadata.req]\nsources = true", 1),
        ("[workspace.metadata.req]\nsources = true", 1),
    ] {
        let dir = project("");
        fs::create_dir(dir.path().join("member")).unwrap();
        fs::write(
            dir.path().join("Cargo.toml"),
            format!(
                "[package]\nname = \"root\"\nversion = \"0.1.0\"\n[lib]\npath = \"lib.rs\"\n[workspace]\nmembers = [\"member\"]\n{metadata}\n"
            ),
        ).unwrap();
        fs::write(
            dir.path().join("member/Cargo.toml"),
            "[package]\nname = \"member\"\nversion = \"0.1.0\"\n[lib]\npath = \"lib.rs\"\n[package.metadata.req]\nfiles = [\"../header.toml\"]\nsources = false\n",
        ).unwrap();
        fs::write(dir.path().join("lib.rs"), "").unwrap();
        fs::write(dir.path().join("member/lib.rs"), "").unwrap();
        // A root-level target must not cause a scan of its entire parent.
        fs::write(dir.path().join("fixture.rs"), "not Rust").unwrap();
        assert!(success(&cli(dir.path(), &["check"])).contains(&format!("{count} resource(s)")));
        assert!(
            success(&cli(dir.path(), &["check", "--input", "header.toml"]))
                .contains("1 resource(s)")
        );
    }
}

#[test]
fn metadata_locator_paths_are_relative_to_the_workspace_root() {
    let dir = project("");
    fs::create_dir_all(dir.path().join("member/src")).unwrap();
    fs::write(
        dir.path().join("Cargo.toml"),
        r#"
[workspace]
members = ["member"]
[workspace.metadata.req]
files = ["header.toml"]
sources = true
"#,
    )
    .unwrap();
    fs::write(
        dir.path().join("header.toml"),
        r#"
[reqif]
datatype = [{id = "DT-TEXT", kind = "string"}]
attribute-definition = [{id = "AD-TEXT", key = "text", datatype = "DT-TEXT"}]
spec-object-type = [{id = "SOT-REQ", attributes = ["AD-TEXT"]}]
"#,
    )
    .unwrap();
    fs::write(
        dir.path().join("member/Cargo.toml"),
        "[package]\nname = \"member\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("member/src/lib.rs"),
        "/// ```reqif-spec\n/// id = \"REQ-MEMBER\"\n/// type = \"SOT-REQ\"\n/// values = { text = \"member requirement\" }\n/// ```\nfn member() {}\n",
    )
    .unwrap();

    let xml = success(&cli(dir.path(), &["export"]));
    assert!(xml.contains("reqif-source:header.toml#"));
    assert!(xml.contains("reqif-rust:member"));
    assert!(!xml.contains(&format!("reqif-source:{}", dir.path().display())));

    let explicit = success(&cli(
        dir.path(),
        &[
            "export",
            "--input",
            "header.toml",
            "--input",
            "member/src/lib.rs",
        ],
    ));
    assert!(explicit.contains("reqif-source:header.toml#"));
    assert!(explicit.contains("reqif-rust:member"));
    assert!(!explicit.contains(&format!("reqif-source:{}", dir.path().display())));
}

#[test]
fn source_scan_appends_sorted_files_and_deduplicates_configured_targets() {
    let dir = project("");
    fs::write(
        dir.path().join("Cargo.toml"),
        r#"
[package]
name = "scan"
version = "0.1.0"
[workspace]
[workspace.metadata.req]
files = ["header.toml", "workspace.toml"]
[package.metadata.req]
files = ["src/z.rs", "package.toml"]
sources = true
[lib]
path = "custom/lib.rs"
[[bin]]
name = "custom-bin"
path = "custom/bin.rs"
[[test]]
name = "custom-test"
path = "custom/test.rs"
[[example]]
name = "custom-example"
path = "custom/example.rs"
[[bench]]
name = "custom-bench"
path = "custom/bench.rs"
"#,
    )
    .unwrap();
    for directory in [
        "src/nested",
        "tests",
        "examples",
        "benches",
        "custom",
        "vendor",
        "target",
        "src/target",
        "src/.git",
    ] {
        fs::create_dir_all(dir.path().join(directory)).unwrap();
    }
    for name in ["workspace", "package"] {
        fs::write(dir.path().join(format!("{name}.toml")), datatype(name)).unwrap();
    }
    fs::write(
        dir.path().join("workspace.toml"),
        format!(
            "{}\n[[reqif.content.spec_types.spec_object_types]]\nidentifier = \"SOT-SCAN\"\nlast_change = \"2026-09-07T00:00:00Z\"\n",
            datatype("workspace")
        ),
    )
    .unwrap();
    let files = [
        "benches/bench.rs",
        "custom/bench.rs",
        "custom/bin.rs",
        "custom/example.rs",
        "custom/lib.rs",
        "custom/test.rs",
        "examples/example.rs",
        "src/nested/a.rs",
        "src/z.rs",
        "tests/test.rs",
    ];
    for file in files {
        fs::write(
            dir.path().join(file),
            format!(
                "#[cfg(any())]\nmod disabled {{\n    /// ```reqif-spec\n    /// id = \"{}\"\n    /// type = \"SOT-SCAN\"\n    /// ```\n    struct Requirement;\n}}",
                file.replace('/', "-")
            ),
        )
        .unwrap();
    }
    for file in [
        "build.rs",
        "custom/sibling.rs",
        "vendor/fixture.rs",
        "target/generated.rs",
        "src/target/generated.rs",
        "src/.git/fixture.rs",
        "src/unrelated.toml",
    ] {
        fs::write(dir.path().join(file), "not valid Rust or ReqIF TOML").unwrap();
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("nested/a.rs", dir.path().join("src/alias.rs")).unwrap();
        std::os::unix::fs::symlink("../vendor", dir.path().join("src/linked")).unwrap();
        std::os::unix::fs::symlink(".", dir.path().join("src/loop.rs")).unwrap();
    }
    assert!(success(&cli(dir.path(), &["check"])).contains("13 resource(s)"));
    let xml = success(&cli(dir.path(), &["export"]));
    assert!(
        xml.find("IDENTIFIER=\"workspace\"").unwrap() < xml.find("IDENTIFIER=\"package\"").unwrap()
    );
    let mut names = vec!["src/z.rs"];
    names.extend(files.into_iter().filter(|file| *file != "src/z.rs"));
    let positions: Vec<_> = names
        .iter()
        .map(|name| {
            xml.find(&format!("IDENTIFIER=\"{}\"", name.replace('/', "-")))
                .unwrap()
        })
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    fs::write(dir.path().join("src/nested/broken.rs"), "fn {").unwrap();
    failure(&cli(dir.path(), &["check"]), "broken.rs");
    assert!(
        success(&cli(dir.path(), &["check", "--input", "header.toml"])).contains("1 resource(s)")
    );
}

#[test]
fn export_stdout_and_atomic_file_roundtrip() {
    let dir = project("[workspace.metadata.req]\nfiles = [\"header.toml\"]");
    let output = cli(dir.path(), &["export", "--format", "xml"]);
    let xml = success(&output);
    assert!(xml.starts_with("<?xml"));
    assert!(output.stderr.is_empty());
    let resource = reqif_xml::load(LoadedSource::new("output.reqif".into(), xml.clone())).unwrap();
    Store::join(vec![resource]).unwrap();
    assert_eq!(
        success(&cli(
            dir.path(),
            &["--output", "-", "--format", "xml", "export"]
        )),
        xml
    );
    fs::write(dir.path().join("out.reqif"), "old content").unwrap();
    assert!(success(&cli(dir.path(), &["export", "--output", "out.reqif"])).is_empty());
    assert_eq!(
        fs::read_to_string(dir.path().join("out.reqif")).unwrap(),
        xml
    );
    success(&cli(dir.path(), &["check", "--input", "out.reqif"]));
    fs::write(dir.path().join("out.xml"), &xml).unwrap();
    success(&cli(dir.path(), &["check", "--input", "out.xml"]));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 4);
}

#[test]
fn failed_validation_or_serialization_preserves_output() {
    let dir = project("");
    let output = dir.path().join("out.xml");
    fs::write(&output, "keep me").unwrap();
    for invalid in [
        "[reqif",
        "[reqif]",
        &HEADER.replace("CLI test", "bad\\u0001character"),
    ] {
        fs::write(dir.path().join("bad.toml"), invalid).unwrap();
        let result = cli(
            dir.path(),
            &["export", "--input", "bad.toml", "--output", "out.xml"],
        );
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        assert_eq!(fs::read_to_string(&output).unwrap(), "keep me");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 4);
    }
}

#[test]
fn output_cannot_alias_input() {
    let dir = project("");
    failure(
        &cli(
            dir.path(),
            &[
                "export",
                "--input",
                "header.toml",
                "--output",
                "./header.toml",
            ],
        ),
        "aliases input",
    );
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("header.toml", dir.path().join("alias.toml")).unwrap();
        failure(
            &cli(
                dir.path(),
                &["export", "--input", "header.toml", "--output", "alias.toml"],
            ),
            "aliases input",
        );
        failure(
            &cli(
                dir.path(),
                &["export", "--input", "alias.toml", "--output", "header.toml"],
            ),
            "aliases input",
        );
        assert!(
            success(&cli(
                dir.path(),
                &["check", "--input", "header.toml", "--input", "alias.toml"]
            ))
            .contains("1 resource(s)")
        );
    }
    assert_eq!(
        fs::read_to_string(dir.path().join("header.toml")).unwrap(),
        HEADER
    );
}

fn multi_root_export_project() -> TempDir {
    let dir = project("");
    fs::write(
        dir.path().join("Cargo.toml"),
        "[workspace]\nmembers = [\"first\", \"second\"]\nresolver = \"2\"\n",
    )
    .unwrap();
    fs::create_dir(dir.path().join("output")).unwrap();
    for name in ["first", "second"] {
        let package = dir.path().join(name);
        fs::create_dir(&package).unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n[lib]\npath = \"lib.rs\"\n[package.metadata.req]\nroot = true\nfiles = [\"document.toml\"]\n"
            ),
        )
        .unwrap();
        fs::write(package.join("lib.rs"), "").unwrap();
        fs::write(
            package.join("document.toml"),
            HEADER.replace("\"DOC\"", &format!("\"DOC-{name}\"")),
        )
        .unwrap();
        fs::write(
            dir.path().join("output").join(format!("{name}.reqif")),
            format!("old {name}"),
        )
        .unwrap();
    }
    dir
}

#[test]
fn index_keeps_roots_separate_and_refreshes_only_after_policies_pass() {
    let dir = multi_root_export_project();
    for (name, priority) in [("first", 1), ("second", 2)] {
        fs::write(
            dir.path().join(name).join("document.toml"),
            format!(
                r#"
[reqif]
datatype = [{{id = "PRIORITY", kind = "integer"}}]
attribute-definition = [{{id = "AD-PRIORITY", key = "priority", datatype = "PRIORITY"}}]
spec-object-type = [{{id = "REQ-TYPE", attributes = ["AD-PRIORITY"]}}]
spec-relation-type = [{{id = "TRACE"}}]
spec-object = [
    {{id = "REQ", type = "REQ-TYPE", values = {{priority = {priority}}}}},
    {{id = "TARGET-{name}", type = "REQ-TYPE"}},
]
spec-relation = [{{id = "REL", type = "TRACE", source = "REQ", target = "TARGET-{name}"}}]
"#
            ),
        )
        .unwrap();
    }
    let manifest = dir.path().join("second/Cargo.toml");
    let mut metadata = fs::read_to_string(&manifest).unwrap();
    metadata.push_str("policies = [\"policy.lua\"]\n");
    fs::write(manifest, metadata).unwrap();
    let policy = dir.path().join("second/policy.lua");
    fs::write(&policy, "").unwrap();

    failure(
        &cli(dir.path(), &["index", "--workspace"]),
        "requires --output",
    );
    failure(
        &cli(
            dir.path(),
            &["index", "--workspace", "--output", "first/document.toml"],
        ),
        "aliases input",
    );
    failure(
        &cli(
            dir.path(),
            &["index", "--workspace", "--output", "output/first.reqif"],
        ),
        "refusing to overwrite non-index file",
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("output/first.reqif")).unwrap(),
        "old first"
    );
    let args = ["index", "--workspace", "--output", "requirements.sqlite"];
    assert!(success(&cli(dir.path(), &args)).contains("Indexed 2 document(s)"));
    let path = dir.path().join("requirements.sqlite");
    let original = fs::read(&path).unwrap();
    let query = |args: &[&str]| {
        cli(
            dir.path(),
            &[&["query", "--index", "requirements.sqlite"][..], args].concat(),
        )
    };
    failure(&query(&["get", "REQ"]), "multiple documents");
    let scopes: serde_json::Value = serde_json::from_slice(&query(&["documents"]).stdout).unwrap();
    assert_eq!(scopes["documents"], serde_json::json!(["first", "second"]));
    let request = ["--document", "second", "get", "REQ"];
    let record: serde_json::Value = serde_json::from_str(&success(&query(&request))).unwrap();
    assert_eq!(record["object"]["values"]["AD-PRIORITY"]["value"], 2);
    failure(
        &query(&["--document", "missing", "get", "REQ"]),
        "unknown document",
    );
    failure(
        &query(&["--document", "first", "get", "TARGET-second"]),
        "unknown object",
    );
    assert_eq!(fs::read(&path).unwrap(), original);
    {
        let db = rusqlite::Connection::open_with_flags(
            &path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let schema_version: i64 = db
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(schema_version, 1);
        let (root_path, built_at): (String, String) = db
            .query_row("SELECT root_path, built_at FROM snapshot", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap();
        assert_eq!(
            Path::new(&root_path).canonicalize().unwrap(),
            dir.path().canonicalize().unwrap()
        );
        assert!(built_at.ends_with('Z'), "{built_at}");
        for (name, priority) in [("first", 1), ("second", 2)] {
            let values: String = db
                .query_row(
                    "SELECT values_json FROM objects
                     WHERE document = ?1 AND id = 'REQ' AND type_id = 'REQ-TYPE'",
                    [name],
                    |row| row.get(0),
                )
                .unwrap();
            let values: serde_json::Value = serde_json::from_str(&values).unwrap();
            assert_eq!(
                values["AD-PRIORITY"],
                serde_json::json!({"kind": "integer", "value": priority})
            );
            let edge: (String, String, String) = db
                .query_row(
                    "SELECT type_id, source_id, target_id FROM relations
                     WHERE document = ?1 AND id = 'REL'",
                    [name],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .unwrap();
            assert_eq!(
                edge,
                ("TRACE".into(), "REQ".into(), format!("TARGET-{name}"))
            );
        }
    }

    fs::write(dir.path().join("first/document.toml"), HEADER).unwrap();
    fs::write(
        &policy,
        "reqif.report({severity = 'error', rule = 'test', message = 'block the index'})",
    )
    .unwrap();
    failure(&cli(dir.path(), &args), "Lua policy validation failed");
    assert_eq!(fs::read(&path).unwrap(), original);

    fs::write(policy, "").unwrap();
    success(&cli(dir.path(), &args));
    let db =
        rusqlite::Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    let (documents, objects, relations): (i64, i64, i64) = db
        .query_row(
            "SELECT (SELECT count(*) FROM documents), (SELECT count(*) FROM objects),
                    (SELECT count(*) FROM relations WHERE document = 'second')",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!((documents, objects, relations), (2, 2, 1));
}

#[test]
fn index_saves_rust_declaration_and_implementation_source_positions() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("coverage.sqlite");
    let result = cli(
        &workspace,
        &[
            "--package",
            "reqif-coverage-demo",
            "index",
            "--output",
            path.to_str().unwrap(),
        ],
    );
    assert!(success(&result).contains("Indexed 1 document(s)"));

    let db =
        rusqlite::Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    let source_path = workspace.join("examples/coverage-demo/src/lib.rs");
    let source = fs::read_to_string(&source_path).unwrap();
    let declaration_id = source.find("/// id = \"SWRS-DEMO-ADD\"").unwrap();
    let declaration = source[..declaration_id].rfind("```reqif-spec").unwrap();
    let implementation = source.find("#[implements(\"SWRS-DEMO-ADD\")]").unwrap();
    for (id, offset, locator) in [
        ("SWRS-DEMO-ADD", declaration, "reqif-rust:addition::Adder"),
        (
            "IMPL-FN-ADD",
            implementation,
            "reqif-rust:addition::Adder::add",
        ),
    ] {
        let (path, start, line, column, alternative_id): (String, i64, i64, i64, String) = db
            .query_row(
                "SELECT source_path, byte_start, source_line, source_column, alternative_id
                 FROM objects WHERE document = 'reqif-coverage-demo' AND id = ?1",
                [id],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )
            .unwrap();
        let before = &source[..offset];
        assert_eq!(Path::new(&path), source_path, "{id}");
        assert_eq!(usize::try_from(start).unwrap(), offset, "{id}");
        assert_eq!(
            usize::try_from(line).unwrap(),
            before.bytes().filter(|&b| b == b'\n').count() + 1,
            "{id}"
        );
        assert_eq!(
            usize::try_from(column).unwrap(),
            before.rsplit('\n').next().unwrap().chars().count() + 1,
            "{id}"
        );
        assert_eq!(alternative_id, locator, "{id}");
    }
    let source_id: String = db
        .query_row(
            "SELECT source_id FROM relations
             WHERE document = 'reqif-coverage-demo'
               AND type_id = 'TYPE-DEMO-IMPLEMENTS' AND target_id = 'SWRS-DEMO-ADD'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(source_id, "IMPL-FN-ADD");
    let query = |args: &[&str]| {
        cli(
            dir.path(),
            &[&["query", "--index", "coverage.sqlite"][..], args].concat(),
        )
    };
    let request = [
        "neighbors",
        "SWRS-DEMO-ADD",
        "--direction",
        "incoming",
        "--relation-type",
        "TYPE-DEMO-IMPLEMENTS",
        "--object-type",
        "TYPE-DEMO-IMPLEMENTATION",
    ];
    let bytes = success(&query(&request));
    assert_eq!(bytes, success(&query(&request)));
    let result: serde_json::Value = serde_json::from_str(&bytes).unwrap();
    assert_eq!(result["object"]["id"], "SWRS-DEMO-ADD");
    let links = result["neighbors"].as_array().unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0]["object"]["id"], "IMPL-FN-ADD");
    assert_eq!(links[0]["relation"]["type_id"], "TYPE-DEMO-IMPLEMENTS");
    assert_eq!(links[0]["relation"]["target_id"], "SWRS-DEMO-ADD");
    assert_ne!(
        result["object"]["source"]["line"],
        links[0]["object"]["source"]["line"]
    );
    assert_eq!(
        links[0]["object"]["source"]["path"],
        source_path.to_str().unwrap()
    );
    for (index, replacement) in [(3, "outgoing"), (5, "NONEXISTENT"), (7, "TYPE-DEMO-TEST")] {
        let mut filtered = request;
        filtered[index] = replacement;
        let result: serde_json::Value = serde_json::from_str(&success(&query(&filtered))).unwrap();
        assert_eq!(result["neighbors"], serde_json::json!([]));
    }
    let first: serde_json::Value = serde_json::from_str(&success(&query(&[
        "objects",
        "--type",
        "TYPE-DEMO-REQUIREMENT",
        "--limit",
        "1",
    ])))
    .unwrap();
    assert_eq!(first["objects"].as_array().unwrap().len(), 1);
    assert_eq!(first["complete"], false);
    drop(db);
    let db = rusqlite::Connection::open(&path).unwrap();
    db.pragma_update(None, "user_version", 99).unwrap();
    failure(
        &query(&["get", "SWRS-DEMO-ADD"]),
        "unsupported ReqIF index schema 99",
    );
}

#[test]
fn index_impact_chooses_shortest_paths_and_reports_only_incomplete_bounds() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("graph.toml"),
        r#"
[reqif]
spec-object-type = [{id = "ITEM"}]
spec-relation-type = [{id = "TRACE"}, {id = "OTHER"}]
spec-object = [{id = "A", type = "ITEM"}, {id = "B", type = "ITEM"},
               {id = "C", type = "ITEM"}, {id = "D", type = "ITEM"},
               {id = "E", type = "ITEM"}, {id = "F", type = "ITEM"}]
spec-relation = [
    {id = "R02", type = "TRACE", source = "A", target = "C"},
    {id = "R01", type = "TRACE", source = "A", target = "B"},
    {id = "R03", type = "TRACE", source = "A", target = "B"},
    {id = "R04", type = "TRACE", source = "B", target = "D"},
    {id = "R05", type = "TRACE", source = "C", target = "D"},
    {id = "R06", type = "TRACE", source = "D", target = "A"},
    {id = "R07", type = "TRACE", source = "D", target = "E"},
    {id = "R08", type = "OTHER", source = "B", target = "F"},
]
"#,
    )
    .unwrap();
    success(&cli(
        dir.path(),
        &["index", "--input", "graph.toml", "--output", "graph.sqlite"],
    ));
    let trace = |direction, extra: &[&str]| {
        let args = [
            "query",
            "--index",
            "graph.sqlite",
            "impact",
            "A",
            "--direction",
            direction,
            "--relation-type",
            "TRACE",
        ];
        serde_json::from_str::<serde_json::Value>(&success(&cli(
            dir.path(),
            &[&args[..], extra].concat(),
        )))
        .unwrap()
    };
    let ids = |result: &serde_json::Value| {
        result["affected"]
            .as_array()
            .unwrap()
            .iter()
            .map(|record| record["object"]["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let exact = trace("outgoing", &["--max-depth", "3", "--limit", "4"]);
    assert_eq!(ids(&exact), ["B", "C", "D", "E"]);
    assert_eq!(exact["complete"], true);
    assert!(exact["truncated_by"].is_null());
    assert_eq!(
        exact["affected"][2]["path"],
        serde_json::json!([
            {"id": "R01", "type_id": "TRACE", "source_id": "A", "target_id": "B"},
            {"id": "R04", "type_id": "TRACE", "source_id": "B", "target_id": "D"},
        ])
    );
    assert_eq!(trace("outgoing", &[]), exact);
    assert_eq!(ids(&trace("incoming", &[])), ["D", "B", "C"]);
    assert_eq!(
        ids(&trace("outgoing", &["--relation-type", "OTHER"])),
        ["B", "C", "D", "F", "E"]
    );
    let depth = trace("outgoing", &["--max-depth", "1"]);
    assert_eq!(ids(&depth), ["B", "C"]);
    assert_eq!(depth["complete"], false);
    assert_eq!(depth["truncated_by"], "depth");
    let count = trace("outgoing", &["--limit", "1"]);
    assert_eq!(ids(&count), ["B"]);
    assert_eq!(count["complete"], false);
    assert_eq!(count["truncated_by"], "results");
}

#[test]
fn multi_root_export_preserves_outputs_on_later_serialization_error() {
    let dir = multi_root_export_project();
    let second_input = dir.path().join("second/document.toml");
    let header = fs::read_to_string(&second_input).unwrap();
    fs::write(
        second_input,
        header.replace("CLI test", "bad\\u0001character"),
    )
    .unwrap();
    success(&cli(dir.path(), &["--workspace", "check"]));

    let result = cli(dir.path(), &["--workspace", "export", "--output", "output"]);
    failure(&result, "invalid XML 1.0 character");
    assert!(result.stdout.is_empty());
    let output = dir.path().join("output");
    assert_eq!(fs::read_dir(&output).unwrap().count(), 2);
    for name in ["first", "second"] {
        assert_eq!(
            fs::read_to_string(output.join(format!("{name}.reqif"))).unwrap(),
            format!("old {name}")
        );
    }
}

#[cfg(unix)]
#[test]
fn multi_root_export_preserves_outputs_on_later_symlink_alias() {
    let dir = multi_root_export_project();
    let output = dir.path().join("output");
    let second_output = output.join("second.reqif");
    let input = dir.path().join("first/document.toml");
    let old_content = fs::read_to_string(&input).unwrap();
    let target = Path::new("../first/document.toml");
    fs::remove_file(&second_output).unwrap();
    std::os::unix::fs::symlink(target, &second_output).unwrap();

    let result = cli(dir.path(), &["--workspace", "export", "--output", "output"]);
    failure(&result, "output output/second.reqif aliases input");
    assert!(result.stdout.is_empty());
    assert_eq!(fs::read_dir(&output).unwrap().count(), 2);
    assert_eq!(
        fs::read_to_string(output.join("first.reqif")).unwrap(),
        "old first"
    );
    assert_eq!(fs::read_link(&second_output).unwrap(), target);
    assert_eq!(fs::read_to_string(input).unwrap(), old_content);
}

#[test]
fn multi_root_export_replaces_each_output_and_cleans_up_temporary_files() {
    let dir = multi_root_export_project();
    let result = cli(dir.path(), &["--workspace", "export", "--output", "output"]);
    assert!(success(&result).is_empty());
    let output = dir.path().join("output");
    assert_eq!(fs::read_dir(&output).unwrap().count(), 2);
    for name in ["first", "second"] {
        let path = output.join(format!("{name}.reqif"));
        let xml = fs::read_to_string(&path).unwrap();
        let resource = reqif_xml::load(LoadedSource::new(path, xml)).unwrap();
        let store = Store::join(vec![resource]).unwrap();
        assert!(store.find(&format!("DOC-{name}")).is_some());
    }
}

#[test]
fn package_roots_include_only_explicit_fragment_resources() {
    let dir = project("");
    fs::write(
        dir.path().join("Cargo.toml"),
        r#"
[workspace]
members = ["app", "shared", "other", "dependency"]
resolver = "2"
"#,
    )
    .unwrap();
    for (name, metadata) in [
        (
            "app",
            "root = true\nfiles = [\"document.toml\", \"app.toml\"]\nincludes = [\"shared\"]",
        ),
        ("shared", "files = [\"shared.toml\"]"),
        (
            "other",
            "root = true\nfiles = [\"document.toml\", \"other.toml\"]",
        ),
        ("dependency", "files = [\"dependency.toml\"]"),
    ] {
        fs::create_dir(dir.path().join(name)).unwrap();
        let dependency = if name == "app" {
            "\n[dependencies]\ndependency = { path = \"../dependency\" }\n"
        } else {
            ""
        };
        fs::write(dir.path().join(name).join("Cargo.toml"), format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n[lib]\npath = \"lib.rs\"\n[package.metadata.req]\n{metadata}\n{dependency}")).unwrap();
        fs::write(dir.path().join(name).join("lib.rs"), "").unwrap();
        fs::write(
            dir.path().join(name).join("document.toml"),
            HEADER.replace("\"DOC\"", &format!("\"DOC-{name}\"")),
        )
        .unwrap();
        fs::write(
            dir.path().join(name).join(format!("{name}.toml")),
            datatype(name),
        )
        .unwrap();
    }
    failure(&cli(dir.path(), &["check"]), "multiple metadata.req.root");
    let xml = success(&cli(dir.path(), &["--package", "app", "export"]));
    assert!(xml.contains("IDENTIFIER=\"DOC-app\""));
    assert!(xml.contains("IDENTIFIER=\"app\""));
    assert!(xml.contains("IDENTIFIER=\"shared\""));
    assert!(!xml.contains("IDENTIFIER=\"dependency\""));
    assert!(!xml.contains("DOC-shared"));
    assert!(!xml.contains("DOC-other"));
    failure(
        &cli(
            dir.path(),
            &["--package", "app", "--input", "header.toml", "check"],
        ),
        "cannot be used",
    );

    failure(
        &cli(dir.path(), &["--workspace", "export"]),
        "cannot export multiple document roots to stdout",
    );
    let output = dir.path().join("output");
    fs::create_dir(&output).unwrap();
    success(&cli(
        dir.path(),
        &["--workspace", "export", "--output", "output"],
    ));
    assert!(output.join("app.reqif").is_file());
    assert!(output.join("other.reqif").is_file());

    fs::write(
        dir.path().join("shared").join("Cargo.toml"),
        "[package]\nname = \"shared\"\nversion = \"0.1.0\"\n[lib]\npath = \"lib.rs\"\n[package.metadata.req]\nfiles = [\"document.toml\", \"shared.toml\"]\n",
    )
    .unwrap();
    failure(
        &cli(dir.path(), &["--package", "app", "check"]),
        "additional header found",
    );
}

#[test]
fn workspace_source_scanning_applies_to_selected_packages_only() {
    let dir = project("");
    fs::write(
        dir.path().join("Cargo.toml"),
        r#"
[workspace]
members = ["root", "included", "unrelated"]
resolver = "2"

[workspace.metadata.req]
sources = true
"#,
    )
    .unwrap();
    for (name, metadata) in [
        (
            "root",
            "root = true\nfiles = [\"types.toml\"]\nincludes = [\"included\"]",
        ),
        ("included", "files = []\nsources = false"),
        ("unrelated", "files = []"),
    ] {
        let package = dir.path().join(name);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n[package.metadata.req]\n{metadata}\n"),
        )
        .unwrap();
        fs::write(
            package.join("src/lib.rs"),
            format!(
                "/// ```reqif-spec\n/// id = \"REQ-{name}\"\n/// type = \"TYPE\"\n/// ```\npub fn example() {{}}\n"
            ),
        )
        .unwrap();
    }
    fs::write(
        dir.path().join("root/types.toml"),
        "[reqif]\nspec-object-type = [{id = \"TYPE\"}]\nspecification = [{id = \"SPEC\", children = [\"REQ-root\", \"REQ-included\"]}]\n",
    )
    .unwrap();
    let xml = success(&cli(dir.path(), &["--package", "root", "export"]));
    assert!(xml.contains("IDENTIFIER=\"REQ-root\""));
    assert!(xml.contains("IDENTIFIER=\"REQ-included\""));
    assert!(!xml.contains("IDENTIFIER=\"REQ-unrelated\""));
}

#[test]
fn selected_roots_load_configured_files_before_sorted_scans() {
    let dir = project("");
    fs::write(
        dir.path().join("Cargo.toml"),
        "[workspace]\nmembers = [\"root\", \"included\"]\nresolver = \"2\"\n[workspace.metadata.req]\nsources = true\n",
    )
    .unwrap();
    for (name, metadata) in [
        (
            "root",
            "root = true\nfiles = [\"types.toml\"]\nincludes = [\"included\"]",
        ),
        (
            "included",
            "files = [\"explicit.toml\", \"../root/src/lib.rs\"]",
        ),
    ] {
        let package = dir.path().join(name);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n[package.metadata.req]\n{metadata}\n"),
        )
        .unwrap();
        fs::write(
            package.join("src/lib.rs"),
            format!(
                "/// ```reqif-spec\n/// id = \"REQ-{name}\"\n/// type = \"TYPE\"\n/// ```\npub fn example() {{}}\n"
            ),
        )
        .unwrap();
    }
    for (file, contents) in [
        (
            "root/types.toml",
            "[reqif]\nspec-object-type = [{id = \"TYPE\"}]\n",
        ),
        (
            "included/explicit.toml",
            "[reqif]\nspec-object = [{id = \"REQ-explicit\", type = \"TYPE\"}]\n",
        ),
        (
            "root/src/extra.rs",
            "/// ```reqif-spec\n/// id = \"REQ-extra\"\n/// type = \"TYPE\"\n/// ```\nfn extra() {}\n",
        ),
    ] {
        fs::write(dir.path().join(file), contents).unwrap();
    }
    let xml = success(&cli(dir.path(), &["--package", "root", "export"]));
    let store = Store::join(vec![
        reqif_xml::load(LoadedSource::new("order.reqif".into(), xml)).unwrap(),
    ])
    .unwrap();
    let order: Vec<_> = store
        .of_kind(K::SpecObject)
        .map(|(_, node)| node.string(A::Identifier).unwrap())
        .collect();
    assert_eq!(
        order,
        ["REQ-explicit", "REQ-root", "REQ-included", "REQ-extra"]
    );
}

#[test]
fn package_include_errors_are_reported() {
    for (includes, expected) in [
        ("[\"missing\"]", "missing workspace package"),
        (
            "[\"shared\", \"shared\"]",
            "duplicate metadata.req.includes",
        ),
        ("[\"shared\"]", "includes cycle"),
    ] {
        let dir = project("");
        fs::write(
            dir.path().join("Cargo.toml"),
            "[workspace]\nmembers = [\"app\", \"shared\"]\n",
        )
        .unwrap();
        for (name, member_includes) in [
            ("app", includes),
            (
                "shared",
                if expected == "includes cycle" {
                    "[\"app\"]"
                } else {
                    "[]"
                },
            ),
        ] {
            fs::create_dir(dir.path().join(name)).unwrap();
            fs::write(dir.path().join(name).join("Cargo.toml"), format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n[lib]\npath = \"lib.rs\"\n[package.metadata.req]\nroot = true\nfiles = [\"document.toml\"]\nincludes = {member_includes}\n")).unwrap();
            fs::write(dir.path().join(name).join("lib.rs"), "").unwrap();
            fs::write(dir.path().join(name).join("document.toml"), HEADER).unwrap();
        }
        failure(&cli(dir.path(), &["--package", "app", "check"]), expected);
    }
}

#[test]
fn checks_and_exports_this_workspace_corpus() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let manifest = root.join("Cargo.toml");
    let dir = tempfile::tempdir().unwrap();
    let args = [
        "check",
        "--manifest-path",
        manifest.to_str().unwrap(),
        "--package",
        "reqif-generic-demo",
    ];
    assert!(success(&cli(dir.path(), &args)).contains("3 resource(s): 7 requirement object(s)"));
    let generic_xml = success(&cli(
        dir.path(),
        &[
            "export",
            "--manifest-path",
            manifest.to_str().unwrap(),
            "--package",
            "reqif-generic-demo",
        ],
    ));
    let generic = Store::join(vec![
        reqif_xml::load(LoadedSource::new("generic.xml".into(), generic_xml)).unwrap(),
    ])
    .unwrap();
    assert!(generic.find("REQIF-SOURCE-RUST-TYPE").is_some());
    assert_eq!(generic.of_kind(K::SpecObject).count(), 7);
    assert_eq!(generic.of_kind(K::SpecHierarchy).count(), 7);
    assert!(generic.find("REQ-GENERIC-TOML").is_some());
    let module = generic
        .of_kind(K::SpecObject)
        .find(|(_, node)| node.string(A::LongName) == Some("addition"))
        .map(|(id, _)| id)
        .unwrap();
    let rust_file = generic
        .of_kind(K::SpecObject)
        .find(|(_, node)| node.string(A::LongName) == Some("examples/generic-demo/src/lib.rs"))
        .map(|(id, _)| id)
        .unwrap();
    let module_hierarchy = generic
        .of_kind(K::SpecHierarchy)
        .find(|(_, node)| node.reference(R::Object) == Some(module))
        .map(|(_, node)| node)
        .unwrap();
    assert_eq!(
        module_hierarchy
            .parent()
            .and_then(|parent| generic.node(parent))
            .and_then(|parent| parent.reference(R::Object)),
        Some(rust_file)
    );
    assert!(
        generic
            .of_kind(K::Specification)
            .any(|(_, node)| node.string(A::LongName) == Some("Source structure"))
    );
    assert!(
        generic
            .of_kind(K::SpecHierarchy)
            .all(|(_, node)| node.attribute(A::IsTableInternal).is_none())
    );
    let xml = success(&cli(
        dir.path(),
        &[
            "export",
            "--manifest-path",
            manifest.to_str().unwrap(),
            "--package",
            "reqif-coverage-demo",
        ],
    ));
    let store = Store::join(vec![
        reqif_xml::load(LoadedSource::new("corpus.xml".into(), xml)).unwrap(),
    ])
    .unwrap();
    assert!(store.find("REQ-RUST-SOURCE").is_none());
    assert!(store.find("SWS-DEMO-USER-ADD").is_some());
    assert!(store.find("SWRS-DEMO-ADD").is_some());
    assert!(store.find("IMPL-FN-ADD").is_some());
    assert!(store.find("TST-ADDS_WITHOUT_OVERFLOW").is_some());
}
