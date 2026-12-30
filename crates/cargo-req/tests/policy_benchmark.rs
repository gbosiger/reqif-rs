use std::{hint::black_box, num::NonZeroUsize, time::Instant};

use reqif_core::{
    loader::{LoadRequest, ResourceLoader, load_resources},
    model::kinds::ReqIfNodeKind,
    store::Store,
};

#[test]
#[ignore = "requires the generated mixed-format fixture; see tools/bench-source-store"]
fn measure_rule_evaluation() {
    let directory = std::env::var_os("REQIF_POLICY_BENCH_FIXTURE").expect("path to mixed-2000");
    let mut paths: Vec<_> = std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    paths.sort();
    let requests: Vec<_> = paths
        .into_iter()
        .map(|path| {
            let loader: &dyn ResourceLoader = match path.extension().and_then(|ext| ext.to_str()) {
                Some("toml") => &reqif_toml::TomlLoader,
                Some("yaml") => &reqif_yaml::YamlLoader,
                Some("md") => &reqif_md::MarkdownLoader,
                Some("rs") => &reqif_rust::RustLoader,
                _ => panic!("unexpected benchmark fixture path: {}", path.display()),
            };
            LoadRequest {
                path,
                locator_path: None,
                loader,
            }
        })
        .collect();
    let store =
        Store::join(load_resources(&requests, NonZeroUsize::new(4).unwrap()).unwrap()).unwrap();
    let count = store.of_kind(ReqIfNodeKind::SpecObject).count();
    assert_eq!(count, 19_000, "expected the size-2000 corpus");
    let rules = reqif_policy::parse_toml(
        r#"
[[rule]]
id = "text.present"
object_type = "SOT-REQ"
require = {attribute = "AD-text"}

[[rule]]
id = "trace.one"
object_type = "SOT-REQ"
require = {outgoing = "SRT-TRACE", related_types = ["SOT-REQ"], min = 1, max = 1}
"#,
    )
    .unwrap();
    assert!(reqif_policy::evaluate(&store, &rules).unwrap().is_empty());
    let mut times = Vec::new();
    for _ in 0..25 {
        let start = Instant::now();
        let violations = black_box(reqif_policy::evaluate(&store, &rules)).unwrap();
        times.push(start.elapsed());
        assert!(violations.is_empty());
    }
    times.sort_unstable();
    println!(
        "{count} objects, two rules, 25 trials: {:.2} ms median",
        times[times.len() / 2].as_secs_f64() * 1_000.0
    );
}
