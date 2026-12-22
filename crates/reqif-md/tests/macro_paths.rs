use reqif_core::{
    model::kinds::{ReqIfAssociationKind as Role, ReqIfNodeKind as Kind},
    source::LoadedSource,
    store::Store,
};

#[test]
fn named_fences_share_the_registered_path_grammar_and_keep_source_spans() {
    let text = concat!(
        r#"```{reqif-yaml}
reqif:
  spec-object-type:
    - id: TYPE
  spec-relation-type:
    - id: TRACE
  declarations:
    custom:
      macros: ['project::type']
      type: TYPE
  annotations:
    evidence:
"#,
        "      macros: ['project::re\u{301}q']\n",
        r#"      type: TYPE
      relation_type: TRACE
      id_prefix: EV
```

```{reqif-declaration:r#project::r#type}
id: REQ
```

```{reqif-declaration:::project::type}
not valid YAML for a declaration
```

```{reqif-annotation:project::r#self}
not valid YAML for an annotation
```

```{reqif-annotation:_}
not valid YAML for an annotation
```

"#,
        "```{reqif-annotation:project::re\u{301}q}\n",
        "item: architecture\ntarget: REQ\n```\n",
    );
    let resource = reqif_md::load(LoadedSource::new("design.md".into(), text.into())).unwrap();
    let store = Store::join(vec![resource]).unwrap();
    let requirement = store.find("REQ").unwrap();
    let (_, relation) = store.of_kind(Kind::SpecRelation).next().unwrap();
    assert_eq!(
        relation.reference(Role::Source),
        store.find("EV-ARCHITECTURE")
    );
    assert_eq!(relation.reference(Role::Target), Some(requirement));
    let target = relation
        .references()
        .iter()
        .find(|reference| reference.role == Role::Target)
        .unwrap();
    assert_eq!(&text[target.location.span.clone().unwrap()], "REQ");
}
