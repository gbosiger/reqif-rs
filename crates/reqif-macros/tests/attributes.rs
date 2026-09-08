use reqif_macros::{relation, reqif_relation, reqif_spec, spec, spec_object, spec_relation, trace};

#[reqif_spec(id = "REQ-001", type = "SOT", values(text = "hello", n = 1))]
struct Service(usize);

/// User documentation remains before the generated ReqIF card.
#[spec_object(
    id = "DOCUMENTED<&>\"'",
    type = "SOT",
    long_name = "A <name>",
    values(text = "A & B")
)]
#[allow(dead_code)]
struct Documented;

#[spec_relation(id = "DOCUMENTED-REL", type = "SRT", source = "A", target = "B")]
#[allow(dead_code)]
fn documented_relation() {}

#[spec(id = "COMPAT-SPEC", type = "SOT")]
#[relation(id = "COMPAT-REL", type = "SRT", source = "A", target = "B")]
#[allow(dead_code)]
fn documented_compatibility_aliases() {}

#[reqif_relation(id = "REL", type = "SRT", source = "A", target = "B", values())]
impl Service {
    #[reqif_spec(id = "METHOD", values = { flags: [true, false], nested: { n: -1 } })]
    #[trace(profile = "implementation", target = unresolved::REQUIREMENT)]
    fn value(&self) -> usize {
        self.0
    }
}

#[reqif_spec(id = "FUNCTION", values(weight = 0.5, nested(text = "hello")))]
#[reqif_relation(id = "OTHER-REL", type = "SRT", source = "A", target = "B")]
#[trace(target = "REQ-001", profile = "demo-tests")]
fn evidence(input: usize) -> usize {
    Service(input).value()
}

#[test]
fn attributes_preserve_items_without_generated_requirement_values() {
    assert_eq!(evidence(42), 42);
}

#[test]
fn shared_attribute_parser_preserves_generic_values() {
    use reqif_syntax::{AttributeFields, ValueKind};
    let fields: AttributeFields = syn::parse_str(
        r#"id = "R", type = "SOT", values(text = "hello", n = -1, array = [true, { x: 0.5 }], nested(key = "v")),"#,
    ).unwrap();
    assert_eq!(fields.id().unwrap().value(), "R");
    assert_eq!(fields.0[1].key, "type");
    let ValueKind::Table(values) = &fields.0[2].value.kind else {
        panic!("expected table")
    };
    assert!(matches!(values[1].value.kind, ValueKind::Integer(-1)));
    assert!(matches!(&values[2].value.kind, ValueKind::Array(v) if v.len() == 2));
    assert!(matches!(&values[3].value.kind, ValueKind::Table(v) if v[0].key == "key"));

    let fields: AttributeFields =
        syn::parse_str(r#"id = "R", values = { text: "hello", n: 1 }"#).unwrap();
    assert!(matches!(&fields.0[1].value.kind, ValueKind::Table(v) if v.len() == 2));
    // Schema checks remain outside the syntax parser.
    let fields: AttributeFields =
        syn::parse_str(r#"id = "R", custom = true, custom = false"#).unwrap();
    assert!(fields.id().is_ok());
    assert!(syn::parse_str::<reqif_syntax::Fields>(r#"id: "R", values: { n: 1 }"#).is_ok());
    assert!(syn::parse_str::<reqif_syntax::Fields>(r#"id = "R""#).is_err());
}

#[test]
fn shared_attribute_parser_rejects_invalid_syntax_and_ids() {
    use reqif_syntax::AttributeFields;
    for source in [
        r#"id = "R", values(n = call())"#,
        r#"id = "R", values(n = 1 + 2)"#,
        r#"id = "R", values(n = 1u32)"#,
        r#"id = "R", values(n = 9223372036854775808)"#,
        r#"id = "R", values(n = 1e999)"#,
        r#"id = "R", values(text = "x"suffix)"#,
        r#"id = "R" type = "SOT""#,
        r#"id: "R""#,
    ] {
        assert!(
            syn::parse_str::<AttributeFields>(source).is_err(),
            "{source}"
        );
    }
    for source in ["", "id = 1", r#"id = "R", id = "S""#, "id(n = 1)"] {
        assert!(
            syn::parse_str::<AttributeFields>(source)
                .unwrap()
                .id()
                .is_err(),
            "{source}"
        );
    }
}

#[test]
fn shared_trace_parser_checks_only_argument_contract() {
    use reqif_syntax::{Target, TraceArgs};
    let args: TraceArgs =
        syn::parse_str(r#"target = "REQ", profile = "demo-implements","#).unwrap();
    assert_eq!(args.profile.value(), "demo-implements");
    assert!(matches!(args.target.0.as_slice(), [Target::Identifier(id)] if id.value() == "REQ"));
    let args: TraceArgs = syn::parse_str(r#"profile = "demo", target = ::module::REQ"#).unwrap();
    assert!(matches!(args.target.0.as_slice(), [Target::Symbol(_)]));
    for source in [
        "",
        r#"profile = "p""#,
        r#"target = "R""#,
        r#"profile = "p", target = "R", unknown = 1"#,
        r#"profile = "p", profile = "q", target = "R""#,
        r#"profile = "p", target = "R", target = "S""#,
        r#"profile = name, target = "R""#,
        r#"profile = "p"suffix, target = "R""#,
        r#"profile = "p", target = "R"suffix"#,
        r#"profile = "p", target = call()"#,
        r#"profile = "p", target = Req::<T>"#,
        r#"profile = "p", target = 1"#,
    ] {
        assert!(syn::parse_str::<TraceArgs>(source).is_err(), "{source}");
    }
}
