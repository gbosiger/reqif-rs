use reqif_core::{
    model::kinds::{ReqIfAssociationKind as R, ReqIfAttributeKind as A},
    source::LoadedSource,
    store::Store,
};

fn source(text: &str) -> LoadedSource {
    LoadedSource::new("design.md".into(), text.into())
}

#[test]
fn fences_and_locators_agree_across_line_endings() {
    let lines = [
        "# Café 🧪",
        "",
        "````text",
        "```{reqif-spec}",
        "id: IGNORED",
        "```",
        "````",
        "",
        "```{reqif-yaml}",
        "reqif: {spec-object-type: [{id: T}]}",
        "```",
        "",
        "~~~{reqif-spec}",
        "id: REQ",
        "type: T",
        "   ~~~~  ",
    ];
    let mixed = lines
        .iter()
        .zip(["\r\n", "\n", "\r"].into_iter().cycle())
        .map(|(line, ending)| format!("{line}{ending}"))
        .collect::<String>();
    for text in [
        lines.join("\n"),
        lines.join("\r\n"),
        lines.join("\r"),
        mixed,
    ] {
        let resource = reqif_md::load(source(&text)).unwrap();
        assert_eq!(resource.authoring.declarations.len(), 2, "{text:?}");
        let store = Store::join(vec![resource]).unwrap();
        let object = store.node(store.find("REQ").unwrap()).unwrap();
        let alternative = object
            .children()
            .iter()
            .find(|child| child.role == R::AlternativeId)
            .unwrap();
        assert_eq!(
            store.node(alternative.node).unwrap().string(A::Identifier),
            Some("reqif-source:design.md#L14:C1"),
            "{text:?}"
        );
    }
}

#[test]
fn mixed_line_endings_preserve_original_yaml_value_spans() {
    let text = "# Café 🧪\r\n\r\
        ```{reqif-yaml}\r\n\
        reqif: {spec-object-type: [{id: T}]}\r\
        ```\r\n\
        ~~~{reqif-spec}\r\
        id: REQ\r\n\
        type: T\n\
        long_name: 'Déjà vu 🧪'\r\
        values: {unknown: 'mauvais 🧪'}\r\n\
        ~~~";
    let resource = reqif_md::load(source(text)).unwrap();
    let Err(errors) = Store::join(vec![resource]) else {
        panic!("an unknown value unexpectedly joined");
    };
    assert_eq!(errors.len(), 1);
    let error = &errors[0];
    assert!(
        error.message.contains("unknown attribute key \"unknown\""),
        "{error}"
    );
    let value = "'mauvais 🧪'";
    let start = text.find(value).unwrap();
    assert_eq!(
        error.location.as_ref().unwrap().span,
        Some(start..start + value.len()),
        "{error}"
    );
}
