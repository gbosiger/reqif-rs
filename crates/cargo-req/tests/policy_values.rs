use reqif_core::{source::LoadedSource, store::Store};
use reqif_policy::{Check, Literal, Rule, evaluate, parse_toml};

#[test]
fn declarative_rules_check_explicit_native_values() {
    let input = r#"
[reqif]
datatype = [
    {id = "S", kind = "string"}, {id = "B", kind = "boolean"},
    {id = "I", kind = "integer"}, {id = "R", kind = "real"},
    {id = "D", kind = "date"}, {id = "X", kind = "xhtml"},
    {id = "E", kind = "enumeration", specified_values = [
        {id = "FIRST", key = 1, other_content = ""},
        {id = "SECOND", key = 2, other_content = ""}
    ]},
]
attribute-definition = [
    {id = "TEXT", key = "text", datatype = "S"},
    {id = "FLAG", key = "flag", datatype = "B"},
    {id = "COUNT", key = "count", datatype = "I"},
    {id = "REAL", key = "real", datatype = "R"},
    {id = "DATE", key = "date", datatype = "D"},
    {id = "XHTML", key = "rich", datatype = "X"},
    {id = "ENUM", key = "choices", datatype = "E", multi_valued = true},
]
spec-object-type = [
    {id = "TYPE", attributes = ["TEXT", "FLAG", "COUNT", "REAL", "DATE", "XHTML", "ENUM"]},
    {id = "UNUSED-TYPE"},
]
spec-object = [{id = "EXPLICIT", type = "TYPE", values = {
    text = "0", flag = false, count = 0, real = 0.5, date = "2026-09-10T12:00:00Z",
    rich = "<p>Hello</p>", choices = ["FIRST", "SECOND"]
}}, {id = "ABSENT", type = "TYPE"}]
"#;
    let resource = reqif_toml::load(LoadedSource::new("values.toml".into(), input.into())).unwrap();
    let store = Store::join(vec![resource]).unwrap();
    let mut xml = Vec::new();
    reqif_xml::write(&store, &mut xml).unwrap();
    let xml = String::from_utf8(xml).unwrap().replace(
        "</ATTRIBUTE-DEFINITION-BOOLEAN>",
        r#"<DEFAULT-VALUE><ATTRIBUTE-VALUE-BOOLEAN THE-VALUE="false"><DEFINITION>
        <ATTRIBUTE-DEFINITION-BOOLEAN-REF>FLAG</ATTRIBUTE-DEFINITION-BOOLEAN-REF>
        </DEFINITION></ATTRIBUTE-VALUE-BOOLEAN></DEFAULT-VALUE></ATTRIBUTE-DEFINITION-BOOLEAN>"#,
    );
    let resource = reqif_xml::load(LoadedSource::new("values.reqif".into(), xml)).unwrap();
    let store = Store::join(vec![resource]).unwrap();
    let mut rules = [
        ("FLAG", Literal::Boolean(false)),
        ("COUNT", Literal::Integer(0)),
        ("REAL", Literal::Real(0.5)),
        ("TEXT", Literal::Text("0".into())),
        ("DATE", Literal::Text("2026-09-10T14:00:00+02:00".into())),
        ("XHTML", Literal::Text("<p>Hello</p>".into())),
        (
            "ENUM",
            Literal::Enumeration(vec!["SECOND".into(), "FIRST".into()]),
        ),
    ]
    .into_iter()
    .map(|(attribute, value)| {
        Rule::new(
            attribute,
            "TYPE",
            Check::Equals {
                attribute: attribute.into(),
                value,
            },
        )
    })
    .collect::<Vec<_>>();
    for attribute in ["FLAG", "COUNT"] {
        rules.push(Rule::new(
            format!("{attribute}-present"),
            "TYPE",
            Check::Present {
                attribute: attribute.into(),
            },
        ));
    }
    let violations = evaluate(&store, &rules).unwrap();
    assert_eq!(violations.len(), rules.len());
    assert!(
        violations
            .iter()
            .all(|violation| violation.subject == "ABSENT")
    );
    let wrong = Rule::new(
        "wrong",
        "TYPE",
        Check::Equals {
            attribute: "FLAG".into(),
            value: Literal::Text("false".into()),
        },
    );
    assert!(
        evaluate(&store, &[wrong])
            .unwrap_err()
            .to_string()
            .contains("incompatible")
    );
    let unused = Rule::new(
        "unused",
        "UNUSED-TYPE",
        Check::Present {
            attribute: "FLAG".into(),
        },
    );
    assert!(
        evaluate(&store, &[unused])
            .unwrap_err()
            .to_string()
            .contains("not owned")
    );
}

#[test]
fn text_policies_check_patterns_parts_words_and_explicit_missing_modes() {
    let document = r#"
[reqif]
datatype = [{id = "STRING", kind = "string"}, {id = "NUMBER", kind = "integer"}]
attribute-definition = [
    {id = "STATE", key = "state", datatype = "STRING"},
    {id = "TITLE", key = "title", datatype = "STRING"},
    {id = "OPTIONAL", key = "note", datatype = "STRING"},
    {id = "REVISION", key = "revision", datatype = "NUMBER"}
]
spec-object-type = [
    {id = "NOTE-TYPE", attributes = ["STATE", "TITLE", "OPTIONAL", "REVISION"]},
    {id = "APPENDIX"}
]
spec-object = [
    {id = "NOTE__a__extra", type = "NOTE-TYPE", values = {state = "ready\n", title = "Clear\u00a0(MUST). must;", note = "", revision = 0}},
    {id = "NOTE__b", type = "NOTE-TYPE", values = {state = "not ready", title = "Must-have", note = "unrecognized", revision = 3}},
    {id = "NOTE__c", type = "NOTE-TYPE"},
    {id = "NOTE__d", type = "APPENDIX"}
]
"#;
    let file = LoadedSource::new("text.toml".into(), document.into());
    let store = Store::join(vec![reqif_toml::load(file).unwrap()]).unwrap();
    let rules = r#"
[[rule]]
id = "id-shape"
object_types = ["NOTE-TYPE", "APPENDIX"]
require.text = {field = "identifier", test = {pattern = '\ANOTE__[a-z_]+\z'}}

[[rule]]
id = "id-parts"
object_types = ["NOTE-TYPE", "APPENDIX"]
require.text = {field = "identifier", test = {parts = {separator = "__", count = 2}}}

[[rule]]
id = "state"
object_type = "NOTE-TYPE"
require.text = {field = {attribute = "STATE"}, test = {pattern = '\Aready(?:\n)?\z'}}

[[rule]]
id = "note"
object_type = "NOTE-TYPE"
require.text = {field = {attribute = "OPTIONAL"}, optional = true, empty_as_missing = true, test = {pattern = '\A(yes|no)\z'}}

[[rule]]
id = "revision"
object_type = "NOTE-TYPE"
require.text = {field = {attribute = "REVISION"}, zero_as_missing = true, test = {pattern = '\A[0-9]+\z'}}

[[rule]]
id = "wording"
object_type = "NOTE-TYPE"
require.text = {field = {attribute = "TITLE"}, optional = true, test = {forbidden_words = ["must"]}}
"#;
    let report = evaluate(&store, &parse_toml(rules).unwrap()).unwrap();
    let subjects: Vec<_> = report
        .iter()
        .map(|message| (message.rule.as_str(), message.subject.as_str()))
        .collect();
    assert_eq!(
        subjects,
        [
            ("id-parts", "NOTE__a__extra"),
            ("state", "NOTE__b"),
            ("state", "NOTE__c"),
            ("note", "NOTE__b"),
            ("revision", "NOTE__a__extra"),
            ("revision", "NOTE__c"),
            ("wording", "NOTE__a__extra"),
            ("wording", "NOTE__a__extra"),
        ]
    );
    for (invalid, needle) in [
        (
            rules.replace("'\\Aready(?:\\n)?\\z'", "'['"),
            "invalid text pattern",
        ),
        (
            rules.replace("attribute = \"STATE\"", "attribute = \"MISSING\""),
            "not an attribute definition",
        ),
        (
            rules.replace("forbidden_words", "unknown"),
            "unknown variant",
        ),
    ] {
        let err = parse_toml(&invalid)
            .and_then(|rules| evaluate(&store, &rules))
            .unwrap_err();
        assert!(err.to_string().contains(needle), "{err}");
    }
}

#[test]
fn endpoint_predicates_check_each_edge_and_emit_missing_field_evidence() {
    let document = r#"
[reqif]
datatype = [{id = "STRING", kind = "string"}, {id = "BOOL", kind = "boolean"}]
attribute-definition = [
    {id = "CLASS", key = "class", datatype = "STRING"},
    {id = "PASSES", key = "valid", datatype = "BOOL"},
    {id = "APPROVED", key = "valid", datatype = "BOOL"}
]
spec-object-type = [
    {id = "SUBJECT", attributes = ["CLASS"]},
    {id = "TEST", attributes = ["PASSES"]},
    {id = "REVIEW", attributes = ["APPROVED"]}
]
spec-relation-type = [{id = "CHECKED"}, {id = "OTHER"}]
spec-object = [
    {id = "NEED", type = "SUBJECT", values = {class = "checked"}},
    {id = "EMPTY", type = "SUBJECT", values = {class = "checked"}},
    {id = "SKIP", type = "SUBJECT", values = {class = "other"}},
    {id = "V-test", type = "TEST", values = {valid = true}},
    {id = "V-review", type = "REVIEW", values = {valid = true}},
    {id = "WRONG-ID", type = "TEST", values = {valid = true}},
    {id = "V-no-value", type = "REVIEW"}
]
spec-relation = [
    {id = "EDGE-1", type = "CHECKED", source = "NEED", target = "V-test"},
    {id = "EDGE-2", type = "CHECKED", source = "NEED", target = "V-review"},
    {id = "EDGE-3", type = "CHECKED", source = "NEED", target = "WRONG-ID"},
    {id = "EDGE-4", type = "CHECKED", source = "NEED", target = "V-no-value"},
    {id = "EDGE-5", type = "OTHER", source = "NEED", target = "WRONG-ID"},
    {id = "EDGE-6", type = "CHECKED", source = "SKIP", target = "WRONG-ID"}
]
"#;
    let file = LoadedSource::new("graph.toml".into(), document.into());
    let store = Store::join(vec![reqif_toml::load(file).unwrap()]).unwrap();
    let rules = parse_toml(r#"
[[rule]]
id = "checks-count"
object_type = "SUBJECT"
when.field = {value = "identifier", test = {equals = "NEED"}}
require = {outgoing = "CHECKED", related_types = ["TEST", "REVIEW"], min = 1}

[[rule]]
id = "checks-every"
object_type = "SUBJECT"
when.all = [
    {field = {value = {attribute = "CLASS"}, test = {equals = "checked"}}},
    {not = {field = {value = "identifier", test = {contains = "SKIP"}}}}
]
message = "Verification evidence must be valid."
[rule.require.every]
outgoing = "CHECKED"
predicate.all = [
    {field = {value = "identifier", test = {matches = '\AV-'}}},
    {any = [
        {field = {value = {attributes = ["PASSES", "APPROVED"]}, test = {not_equals = false}, report_missing = true}},
        {field = {value = "identifier", test = {contains = "-waived"}}},
    ]}
]
"#).unwrap();
    let violations = evaluate(&store, &rules).unwrap();
    assert_eq!(violations.len(), 3);
    assert!(
        violations
            .iter()
            .all(|violation| violation.rule == "checks-every")
    );
    assert_eq!(violations[0].subject, "NEED");
    assert!(violations[0].message.contains("WRONG-ID"));
    assert_eq!(violations[1].subject, "V-no-value");
    assert!(violations[1].message.contains("APPROVED"));
    assert_eq!(violations[2].subject, "NEED");
    assert!(violations[2].message.contains("EDGE-4"));
    assert_eq!(violations[2].related, vec![violations[1].location.clone()]);
}
