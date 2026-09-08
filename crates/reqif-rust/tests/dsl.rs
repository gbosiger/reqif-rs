use reqif_core::{
    authoring::AuthoringValueKind,
    events::Value,
    model::kinds::{ReqIfAssociationRole as R, ReqIfAttributeKind as A, ReqIfNodeKind as K},
    source::LoadedSource,
    store::{Diagnostic, Store},
};

const TYPES: &str = r#"
[reqif]
datatype = [{id = 'DT', kind = 'string'}, {id = 'INT', kind = 'integer'}, {id = 'BOOL', kind = 'boolean'}, {id = 'REAL', kind = 'real'}]
attribute-definition = [
 {id = 'TEXT', key = 'text', datatype = 'DT'},
 {id = 'PRIORITY', key = 'priority', datatype = 'INT'},
 {id = 'ENABLED', key = 'enabled', datatype = 'BOOL'},
 {id = 'WEIGHT', key = 'weight', datatype = 'REAL'},
 {id = 'TARGET', key = 'target', datatype = 'DT'},
 {id = 'EVIDENCE', key = 'evidence', datatype = 'DT'}
]
spec-object-type = [
 {id = 'SOT-REQ', attributes = ['TEXT', 'PRIORITY', 'ENABLED', 'WEIGHT']},
 {id = 'COVERAGE', attributes = ['TARGET', 'EVIDENCE']}
]
[reqif.annotations.implements]
type = 'COVERAGE'
target = 'target'
evidence = 'evidence'
[reqif.annotations.tests]
type = 'COVERAGE'
target = 'target'
evidence = 'evidence'
"#;

fn source(path: &str, text: &str) -> LoadedSource {
    LoadedSource::new(path.into(), text.into())
}

fn join(text: &str, types: &str) -> Result<Store, Vec<Diagnostic>> {
    Store::join(vec![
        reqif_rust::load(source("code.rs", text))?,
        reqif_toml::load(source("types.toml", types))?,
    ])
}

#[test]
fn shared_toml_types_profiles_and_original_literal_spans() {
    let text = concat!(
        "\u{feff}#!/usr/bin/env rust-script\r\n// café\r\n",
        "use reqif_macros::{reqif, implements, tests};\r\n",
        "const MY_REQ: reqif_core::Requirement = reqif! {\r\n",
        "id: \"REQ-001\", type: \"SOT-REQ\",\r\n",
        "values: {text: \"caf\\u{e9}\\nlogin\", priority: -1, enabled: true, weight: 0.5}};\r\n",
        "#[implements(MY_REQ)] fn login() {}\r\n",
        "#[test] #[tests(\"REQ-001\")] fn verifies() {}\r\n"
    );
    let resource = reqif_rust::load(source("code.rs", text)).unwrap();
    assert_eq!(resource.authoring.declarations.len(), 4);
    assert_eq!(
        resource.authoring.declarations[0].symbol.as_deref(),
        Some("MY_REQ")
    );
    assert!(resource.authoring.annotations.is_empty());
    for annotation in &resource.authoring.declarations[1..] {
        assert_eq!(annotation.family, "annotation-use");
        assert!(text[annotation.value.span.clone()].starts_with("#["));
    }
    let store = join(text, TYPES).unwrap();
    assert_eq!(store.of_kind(K::SpecObject).count(), 3);
    for (kind, expected, spelling) in [
        (
            K::AttributeValueString,
            Value::String("café\nlogin".into()),
            "\"caf\\u{e9}\\nlogin\"",
        ),
        (K::AttributeValueInteger, Value::Integer(-1), "-1"),
        (K::AttributeValueBoolean, Value::Boolean(true), "true"),
        (K::AttributeValueReal, Value::Float(0.5), "0.5"),
    ] {
        let (_, node) = store
            .of_kind(kind)
            .find(|(_, node)| node.parent() == store.find("REQ-001"))
            .unwrap();
        let attr = node
            .attributes()
            .iter()
            .find(|a| a.kind == A::TheValue)
            .unwrap();
        assert_eq!(node.attribute(A::TheValue), Some(&expected));
        assert_eq!(attr.location.path.to_str(), Some("code.rs"));
        assert_eq!(&text[attr.location.span.clone().unwrap()], spelling);
    }
    let evidence: Vec<_> = store
        .of_kind(K::AttributeValueString)
        .filter(|(_, n)| n.reference(R::Definition) == store.find("EVIDENCE"))
        .map(|(_, n)| n.string(A::TheValue).unwrap())
        .collect();
    assert_eq!(evidence, ["code.rs::login", "code.rs::verifies"]);
}

#[test]
fn context_cfg_opaque_bodies_and_wrapper_items_are_static() {
    let text = r##"
        opaque! { reqif! { id: "IGNORED" } }
        macro_rules! template { () => { reqif! { id: "IGNORED" } }; }
        #[reqif_macros::wrapper(covers)]
        macro_rules! envelope { ($($t:tt)*) => {}; }
        mod auth {
            #[cfg(any())]
            const LOGIN: reqif_core::Requirement = ::reqif_macros::reqif! { id: "LOGIN", type: "SOT-REQ" };
            #[reqif_macros::implements(LOGIN)] fn login() {
                let anonymous = reqif! { id: "LOCAL", type: "SOT-REQ" };
                reqif! { id: "STATEMENT", type: "SOT-REQ" };
            }
            impl Service {
                #[tests("LOGIN")] fn verify() {}
            }
            envelope! { covers = r"[reqif]";
                #[implements(auth::LOGIN)] fn wrapped() {}
                const WRAPPED: reqif_core::Requirement = reqif! { id: "WRAPPED", type: "SOT-REQ" };
            }
        }
        #[implements(auth::LOGIN)] fn outer() {}
        alias! { id: "IGNORED" }
        req!("IGNORED");
    "##;
    let resource = reqif_rust::load(source("code.rs", text)).unwrap();
    let symbols: Vec<_> = resource
        .authoring
        .declarations
        .iter()
        .filter(|d| d.family == "spec-object")
        .map(|d| d.symbol.as_deref())
        .collect();
    assert_eq!(
        symbols,
        [Some("auth::LOGIN"), None, None, Some("auth::WRAPPED")]
    );
    let mut items: Vec<_> = resource
        .authoring
        .annotations
        .iter()
        .map(|a| a.item.as_str())
        .collect();
    items.extend(resource.authoring.declarations.iter().filter_map(|d| {
        if d.family != "annotation-use" {
            return None;
        }
        let AuthoringValueKind::Table(fields) = &d.value.kind else {
            panic!()
        };
        if !fields.iter().any(|(key, value)| {
            key == "path"
                && matches!(
                    &value.kind, AuthoringValueKind::Scalar(Value::String(path))
                        if matches!(path.as_ref(), "implements" | "tests")
                )
        }) {
            return None;
        }
        fields
            .iter()
            .find_map(|(key, value)| match (key.as_str(), &value.kind) {
                ("item", AuthoringValueKind::Scalar(Value::String(item))) => Some(item.as_ref()),
                _ => None,
            })
    }));
    assert_eq!(
        items,
        [
            "auth::login",
            "auth::Service::verify",
            "auth::wrapped",
            "outer"
        ]
    );
    assert_eq!(join(text, TYPES).unwrap().of_kind(K::SpecObject).count(), 8);
}

#[test]
fn malformed_and_non_literal_values_fail_at_load() {
    for body in [
        "",
        "id: 1",
        "id: concat!(\"R\", \"1\")",
        "id: \"R\", values: {text: variable}",
        "id: \"R\", values: {text: \"a\" + \"b\"}",
        "id: \"R\", values: {text: 'x'}",
        "id: \"R\", values: {n: 1u32}",
        "id: \"R\", values: {n: 9223372036854775808}",
        "id: \"R\", values: {n: -9223372036854775809}",
        "id: \"R\", values: {n: 1e999}",
        "id = \"R\"",
        "r#\"TOML\"#",
    ] {
        let text = format!("fn f() {{ reqif! {{ {body} }}; }}");
        let errors = reqif_rust::load(source("bad.rs", &text))
            .err()
            .expect("invalid syntax accepted");
        for error in errors {
            let span = error.location.unwrap().span.unwrap();
            assert!(
                span.start <= span.end && span.end <= text.len(),
                "{body}: {span:?}"
            );
        }
    }
    for target in ["", "A, B", "A,", "call()", "1", "A::<T>", "\"R\"suffix"] {
        let text = format!("#[reqif_macros::implements({target})] fn f() {{}}");
        assert!(
            reqif_rust::load(source("bad.rs", &text)).is_err(),
            "{target}"
        );
    }
}

#[test]
fn generic_maps_arrays_and_numeric_limits_survive_collection() {
    let text = r##"const R: reqif_core::Requirement = reqif! {
        id: r"R", type: "SOT-REQ", values: {
            "text": "login", priority: -9223372036854775808,
            enabled: true, weight: -0.5, extra: [0xff, {"type": "literal"}]
        }
    };"##;
    let resource = reqif_rust::load(source("code.rs", text)).unwrap();
    let AuthoringValueKind::Table(fields) = &resource.authoring.declarations[0].value.kind else {
        panic!()
    };
    let AuthoringValueKind::Table(values) = &fields[2].1.kind else {
        panic!()
    };
    assert_eq!(
        values[1].1.kind,
        AuthoringValueKind::Scalar(Value::Integer(i64::MIN))
    );
    let AuthoringValueKind::Array(array) = &values[4].1.kind else {
        panic!()
    };
    assert_eq!(
        array[0].kind,
        AuthoringValueKind::Scalar(Value::Integer(255))
    );
    assert_eq!(&text[values[1].1.span.clone()], "-9223372036854775808");
}

#[test]
fn core_rejects_unknown_fields_types_symbols_profiles_and_collisions() {
    for (text, types, expected) in [
        (
            "const R: T = reqif! {id: \"R\", type: \"MISSING\"};",
            TYPES.to_owned(),
            "missing",
        ),
        (
            "const R: T = reqif! {id: \"R\", type: \"SOT-REQ\", typo: true};",
            TYPES.to_owned(),
            "unknown authoring field",
        ),
        (
            "const R: T = reqif! {id: \"R\", id: \"R2\", type: \"SOT-REQ\"};",
            TYPES.to_owned(),
            "duplicate authoring key",
        ),
        (
            "#[implements(MISSING)] fn f() {}",
            TYPES.to_owned(),
            "missing requirement symbol",
        ),
        (
            "#[implements(\"MISSING\")] fn f() {}",
            TYPES.to_owned(),
            "annotation target",
        ),
        (
            "#[reqif_macros::tests(R)] fn f() {}",
            TYPES.replace("[reqif.annotations.tests]", "[reqif.annotations.other]"),
            "missing annotation profile",
        ),
        (
            "",
            TYPES.replace("type = 'COVERAGE'", "type = 'MISSING'"),
            "annotation type",
        ),
        (
            "const R: T = reqif! {id: \"R1\", type: \"SOT-REQ\"}; const R: T = reqif! {id: \"R2\", type: \"SOT-REQ\"};",
            TYPES.to_owned(),
            "duplicate authoring symbol",
        ),
    ] {
        let errors = join(text, &types)
            .err()
            .expect("invalid authoring accepted");
        assert!(
            errors
                .iter()
                .any(|e| e.message.to_lowercase().contains(expected)),
            "{expected}: {errors:?}"
        );
    }
    let text = "const R: T = reqif! {id: \"R1\", type: \"SOT-REQ\"};";
    let errors = Store::join(vec![
        reqif_rust::load(source("a.rs", text)).unwrap(),
        reqif_rust::load(source("b.rs", &text.replace("R1", "R2"))).unwrap(),
        reqif_toml::load(source("types.toml", TYPES)).unwrap(),
    ])
    .err()
    .unwrap();
    assert!(errors[0].message.contains("duplicate authoring symbol"));
}

#[test]
fn marker_free_source_has_no_authoring_or_automatic_header() {
    let resource = reqif_rust::load(source("empty.rs", "fn ordinary() {}")).unwrap();
    assert!(resource.authoring.declarations.is_empty());
    assert!(resource.authoring.annotations.is_empty());
    assert!(Store::join(vec![resource]).is_err());
}

#[test]
fn bare_names_are_reserved_and_symbols_resolve_across_files_not_imports() {
    let annotation = r#"
        use reqif_macros::{reqif as renamed, implements as aliased};
        renamed! { not authoring syntax }
        #[aliased(MISSING)] fn ignored() {}
        #[implements(requirements::LOGIN)] fn implemented() {}
    "#;
    let declarations = r#"
        mod requirements {
            const LOGIN: T = reqif! { id: "LOGIN", type: "SOT-REQ" };
        }
    "#;
    let store = Store::join(vec![
        reqif_rust::load(source("annotations.rs", annotation)).unwrap(),
        reqif_rust::load(source("declarations.rs", declarations)).unwrap(),
        reqif_toml::load(source("types.toml", TYPES)).unwrap(),
    ])
    .unwrap();
    assert_eq!(store.of_kind(K::SpecObject).count(), 2);
    let (_, evidence) = store
        .of_kind(K::AttributeValueString)
        .find(|(_, n)| n.reference(R::Definition) == store.find("EVIDENCE"))
        .unwrap();
    assert_eq!(
        evidence.string(A::TheValue),
        Some("annotations.rs::implemented")
    );
}
