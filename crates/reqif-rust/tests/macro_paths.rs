use reqif_core::{
    model::kinds::{ReqIfAssociationKind as Role, ReqIfNodeKind as Kind},
    source::LoadedSource,
    store::{Diagnostic, Store},
};

const TYPES: &str = r#"
[reqif]
datatype = [{id = "DT", kind = "string"}]
attribute-definition = [{id = "TEXT", key = "text", datatype = "DT"}]
spec-object-type = [{id = "REQ", attributes = ["TEXT"]}]
spec-object = [{id = "A", type = "REQ"}]
spec-relation-type = [{id = "TRACE"}]
"#;

fn join(toml: &str, rust: &str) -> Result<Store, Vec<Diagnostic>> {
    let config = reqif_toml::load(LoadedSource::new("types.toml".into(), toml.into())).unwrap();
    let source = reqif_rust::load(LoadedSource::new("items.rs".into(), rust.into())).unwrap();
    Store::join(vec![config, source])
}

#[test]
fn project_profiles_match_exact_paths_with_raw_and_unicode_identifiers() {
    let toml = format!(
        r#"{TYPES}
[reqif.annotations.evidence]
macros = ["type"]
type = "REQ"
relation_type = "TRACE"
id_prefix = "IMPL"

[reqif.declarations.requirement]
macros = ["project::match", "r#project::r#plain", "project::re\u0301q", "project::doc", "project::reqif_hierarchy"]
type = "REQ"
"#
    );
    let rust = concat!(
        r#"
#[::r#type("A")]
fn evidence() {}

#[::r#project::r#match(id = "RAW")]
fn raw() {}

#[project::plain(id = "PLAIN")]
fn plain() {}

#[project::réq(unregistered_arguments)]
fn different_unicode_spelling() {}

#[r#match(unregistered_arguments)]
fn bare_is_not_qualified() {}

#[project::r#doc(id = "DOC")]
fn qualified_doc() {}

#[::project::reqif_hierarchy(id = "HIER")]
fn qualified_hierarchy() {}
"#,
        "#[project::re\u{301}q(id = \"UNICODE\")]\nfn combining_mark() {}\n",
    );
    let store = join(&toml, rust).unwrap();
    for id in [
        "A",
        "IMPL-EVIDENCE",
        "RAW",
        "PLAIN",
        "DOC",
        "HIER",
        "UNICODE",
    ] {
        assert!(store.find(id).is_some(), "missing object {id}");
    }
    let (_, relation) = store.of_kind(Kind::SpecRelation).next().unwrap();
    assert_eq!(
        relation.reference(Role::Source),
        store.find("IMPL-EVIDENCE")
    );
    assert_eq!(relation.reference(Role::Target), store.find("A"));
}

#[test]
fn reserved_source_attributes_are_recognized_only_without_path_qualification() {
    let rust = r##"
#[r#doc = r#"```reqif-spec
id = "B"
type = "REQ"
```
"#]
fn documented() {}

#[r#reqif_specification(id = "SPEC")]
fn specification() {}

#[r#reqif_hierarchy(id = "H", parent = "SPEC", object = "B")]
fn hierarchy() {}

#[::reqif_hierarchy(ignored)]
#[::r#reqif_specification(ignored)]
#[::doc = "```reqif-spec"]
fn qualified() {}
"##;
    let store = join(TYPES, rust).unwrap();
    assert!(store.find("SPEC").is_some());
    let hierarchy = store.node(store.find("H").unwrap()).unwrap();
    assert_eq!(hierarchy.reference(Role::Object), store.find("B"));
    assert!(hierarchy.reference(Role::Object).is_some());
}

#[test]
fn invalid_and_reserved_paths_are_configuration_errors() {
    for profile in ["annotations", "declarations"] {
        for path in [
            "::project::attr",
            "project::r#_",
            "r#self::attr",
            "project::r#super",
            "r#crate::attr",
            "project::r#Self",
            "project::\u{301}name",
            "doc",
            "r#doc",
            "reqif_specification",
            "r#reqif_specification",
            "reqif_hierarchy",
            "r#reqif_hierarchy",
        ] {
            let toml =
                format!("{TYPES}\n[reqif.{profile}.p]\nmacros = [\"{path}\"]\ntype = \"REQ\"\n");
            let errors = join(&toml, "").err().expect(path);
            let diagnostic = &errors[0];
            assert!(diagnostic.message.contains("macro path"), "{diagnostic:?}");
            let location = diagnostic.location.as_ref().unwrap();
            assert_eq!(location.path, std::path::Path::new("types.toml"));
            assert_eq!(&toml[location.span.clone().unwrap()], format!("\"{path}\""));
        }
    }
}

#[test]
fn raw_and_logical_spellings_cannot_register_the_same_path_twice() {
    for (first, second) in [
        ("annotations", "annotations"),
        ("declarations", "declarations"),
        ("declarations", "annotations"),
    ] {
        let annotation_type = if first == "annotations" {
            "relation_type = \"TRACE\""
        } else {
            ""
        };
        let toml = format!(
            r#"{TYPES}
[reqif.{first}.a]
macros = ["project::type"]
type = "REQ"
{annotation_type}

[reqif.{second}.b]
macros = ["r#project::r#type"]
type = "REQ"
"#
        );
        let errors = join(&toml, "").err().expect("duplicate paths");
        let diagnostic = &errors[0];
        assert!(diagnostic.message.contains("duplicate"), "{diagnostic:?}");
        let location = diagnostic.location.as_ref().unwrap();
        assert_eq!(location.path, std::path::Path::new("types.toml"));
        assert_eq!(
            &toml[location.span.clone().unwrap()],
            "\"r#project::r#type\""
        );
    }
}
