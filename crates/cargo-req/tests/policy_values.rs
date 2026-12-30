use reqif_core::{source::LoadedSource, store::Store};
use reqif_policy::{Check, Literal, Rule, evaluate};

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
