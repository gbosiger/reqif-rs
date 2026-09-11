use std::{fs, path::PathBuf};

use reqif_core::{
    model::kinds::{ReqIfAssociationKind as R, ReqIfNodeKind as K},
    source::LoadedSource,
    store::Store,
};

#[test]
fn generated_profile_loads_s_core_declarations_and_links() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let resources = vec![
        reqif_toml::load(LoadedSource::new(
            "document.toml".into(),
            fs::read_to_string(root.join("document.toml")).unwrap(),
        ))
        .unwrap(),
        reqif_toml::load(LoadedSource::new(
            "profile.toml".into(),
            fs::read_to_string(root.join("generated/profile.toml")).unwrap(),
        ))
        .unwrap(),
        reqif_toml::load(LoadedSource::new(
            "requirements.toml".into(),
            fs::read_to_string(root.join("requirements.toml")).unwrap(),
        ))
        .unwrap(),
        reqif_rust::load(LoadedSource::new(
            "src/lib.rs".into(),
            fs::read_to_string(root.join("src/lib.rs")).unwrap(),
        ))
        .unwrap(),
    ];
    let store = Store::join(resources).unwrap();
    assert_eq!(store.of_kind(K::SpecObject).count(), 2);
    let relation = store.of_kind(K::SpecRelation).next().unwrap().1;
    assert_eq!(
        relation.reference(R::Source),
        store.find("testcase__resource_loader__loads_toml")
    );
    assert_eq!(
        relation.reference(R::Target),
        store.find("tool_req__resource_loader")
    );
    assert_eq!(
        relation.reference(R::Type),
        store.find("SRT-SCORE-FULLY-VERIFIES")
    );
}
