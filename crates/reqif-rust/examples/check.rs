//! A small host for the input adapters, not yet a cargo subcommand or exporter.
use std::{num::NonZeroUsize, path::PathBuf, process::ExitCode};

use reqif_core::{
    loader::{LoadRequest, load_resources},
    model::kinds::{ReqIfAttributeKind as A, ReqIfNodeKind as N},
    store::Store,
};
use reqif_rust::RustLoader;
use reqif_toml::TomlLoader;

fn main() -> ExitCode {
    let paths: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if paths.is_empty() {
        eprintln!("usage: cargo run -p reqif-rust --example check -- <file.toml|file.rs> ...");
        return ExitCode::FAILURE;
    }
    let mut requests = Vec::new();
    for path in paths {
        let loader: &dyn reqif_core::loader::ResourceLoader =
            match path.extension().and_then(|s| s.to_str()) {
                Some("toml") => &TomlLoader,
                Some("rs") => &RustLoader,
                _ => {
                    eprintln!("{}: unsupported input extension", path.display());
                    return ExitCode::FAILURE;
                }
            };
        requests.push(LoadRequest {
            path,
            locator_path: None,
            loader,
        });
    }
    let workers = std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
    match load_resources(&requests, workers).and_then(Store::join) {
        Ok(store) => {
            println!(
                "{}: {} requirements from {} resources",
                store
                    .of_kind(N::Header)
                    .next()
                    .unwrap()
                    .1
                    .string(A::Title)
                    .unwrap(),
                store.of_kind(N::SpecObject).count(),
                store.sources().len()
            );
            for (_, object) in store.of_kind(N::SpecObject) {
                println!(
                    "{}: {}",
                    object.string(A::Identifier).unwrap(),
                    object.string(A::LongName).unwrap_or("(untitled)")
                );
            }
            ExitCode::SUCCESS
        }
        Err(errors) => {
            for error in errors {
                eprintln!("{error}");
                for related in error.related {
                    eprintln!("  related: {} {:?}", related.path.display(), related.span);
                }
            }
            ExitCode::FAILURE
        }
    }
}
