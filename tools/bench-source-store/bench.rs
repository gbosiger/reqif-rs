use std::error::Error;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::time::Instant;

use reqif_core::loader::{LoadRequest, ResourceLoader, load_resources};
use reqif_core::model::ReqIfNodeKind;
use reqif_core::store::{Diagnostic, Store};

fn diagnostics(errors: Vec<Diagnostic>) -> io::Error {
    io::Error::other(format!("{errors:#?}"))
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let workers: NonZeroUsize = args
        .next()
        .ok_or("missing worker count")?
        .to_string_lossy()
        .parse()?;
    let mode = args
        .next()
        .ok_or("missing mode: check, export, direct, parse, split")?;
    let output = if mode == "export" || mode == "direct" {
        Some(PathBuf::from(args.next().ok_or("missing output file")?))
    } else {
        None
    };
    let requests = args
        .map(|arg| {
            let path = PathBuf::from(arg);
            let loader: &dyn ResourceLoader = match path.extension().and_then(|ext| ext.to_str()) {
                Some("toml") => &reqif_toml::TomlLoader,
                Some("yaml") => &reqif_yaml::YamlLoader,
                Some("md") => &reqif_md::MarkdownLoader,
                Some("rs") => &reqif_rust::RustLoader,
                _ => return Err(format!("unrecognized input: {}", path.display())),
            };
            Ok(LoadRequest {
                locator_path: Some(path.file_name().ok_or("missing file name")?.into()),
                path,
                loader,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let start = Instant::now();
    let fragments = load_resources(&requests, workers).map_err(diagnostics)?;
    let load_ms = start.elapsed().as_secs_f64() * 1_000.0;
    if mode == "parse" {
        println!("{load_ms:.3},0,0,0,0,0,0");
        return Ok(());
    }

    let start = Instant::now();
    let (fragments, lowering_ms) = if mode == "split" {
        let lowered = reqif_core::authoring::resolve(fragments).map_err(diagnostics)?;
        (lowered, start.elapsed().as_secs_f64() * 1_000.0)
    } else {
        (fragments, 0.0)
    };
    let store = Store::join(fragments).map_err(diagnostics)?;
    let join_ms = start.elapsed().as_secs_f64() * 1_000.0;

    let start = Instant::now();
    let mut output_size = 0;
    if let Some(output) = output {
        let mut file = File::create(output)?;
        if mode == "direct" {
            reqif_xml::write(&store, &mut file)?;
            file.flush()?;
        } else {
            let mut writer = BufWriter::with_capacity(64 * 1024, &mut file);
            reqif_xml::write(&store, &mut writer)?;
            writer.flush()?;
        }
        output_size = file.metadata()?.len();
    }
    let export_ms = if mode == "check" || mode == "split" {
        0.0
    } else {
        start.elapsed().as_secs_f64() * 1_000.0
    };
    let nodes = store.nodes().count();
    let objects = store.of_kind(ReqIfNodeKind::SpecObject).count();
    let relations = store.of_kind(ReqIfNodeKind::SpecRelation).count();
    if mode == "split" {
        eprintln!(
            "compact_lower_ms={lowering_ms:.3} structural_join_ms={:.3}",
            join_ms - lowering_ms
        );
    }
    println!(
        "{load_ms:.3},{join_ms:.3},{export_ms:.3},{nodes},{objects},{relations},{output_size}"
    );
    Ok(())
}
