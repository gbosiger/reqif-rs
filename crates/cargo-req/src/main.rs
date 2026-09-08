use std::{
    collections::HashSet,
    error::Error,
    io::{self, Write},
    num::NonZeroUsize,
    path::{Path, PathBuf},
    process::ExitCode,
};

use cargo_metadata::MetadataCommand;
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};
use reqif_core::{
    loader::{LoadRequest, ResourceLoader, load_resources},
    model::kinds::ReqIfNodeKind,
    store::{Diagnostic, Store},
};

#[derive(Parser)]
#[command(
    name = "cargo req",
    version,
    about = "Check project requirements and export ReqIF XML"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    /// Cargo manifest used for metadata discovery.
    #[arg(long, global = true, value_name = "Cargo.toml")]
    manifest_path: Option<PathBuf>,
    /// Maximum concurrent resource loaders (defaults to available parallelism).
    #[arg(long, global = true)]
    jobs: Option<NonZeroUsize>,
    /// Input file relative to the current directory; repeat to override discovery.
    #[arg(long, global = true, value_name = "FILE")]
    input: Vec<PathBuf>,
    /// Export format.
    #[arg(long, global = true, value_enum, default_value = "xml")]
    format: Format,
    /// Export destination; '-' writes XML to stdout.
    #[arg(long, global = true, default_value = "-", value_name = "PATH")]
    output: PathBuf,
}

#[derive(Subcommand)]
enum Command {
    /// Load and validate all project requirements.
    Check,
    /// Load, validate, and export the merged document.
    Export,
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Xml,
}

fn main() -> ExitCode {
    let mut args: Vec<_> = std::env::args_os().collect();
    // Cargo invokes external subcommands as `cargo-req req ...`.
    if args.get(1).is_some_and(|arg| arg == "req") {
        args.remove(1);
    }
    // Clap propagates global values by replacement, not by appending across
    // subcommands. Collect this repeatable option at both levels explicitly.
    let mut command = Cli::command().mut_arg("input", |arg| arg.global(false));
    let input = command
        .get_arguments()
        .find(|arg| arg.get_id() == "input")
        .unwrap()
        .clone();
    command = command.mut_subcommands(|subcommand| subcommand.arg(input.clone()));
    let matches = command.get_matches_from(args);
    let mut cli = Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
    if let Some((_, subcommand)) = matches.subcommand()
        && let Some(inputs) = subcommand.get_many::<PathBuf>("input")
    {
        cli.input.extend(inputs.cloned());
    }
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn metadata_files(
    metadata: &serde_json::Value,
    base: &Path,
    owner: &str,
    paths: &mut Vec<PathBuf>,
) -> Result<bool, Box<dyn Error>> {
    let Some(req) = metadata.get("req") else {
        return Ok(false);
    };
    let req = req
        .as_object()
        .ok_or_else(|| format!("{owner}: metadata.req must be a table"))?;
    if req.keys().any(|key| key != "files" && key != "sources") {
        return Err(
            format!("{owner}: unknown metadata.req field (expected files or sources)").into(),
        );
    }
    let sources = match req.get("sources") {
        None => false,
        Some(value) => value
            .as_bool()
            .ok_or_else(|| format!("{owner}: metadata.req.sources must be a boolean"))?,
    };
    if sources && !req.contains_key("files") {
        return Ok(true);
    }
    let files = req
        .get("files")
        .and_then(|files| files.as_array())
        .ok_or_else(|| format!("{owner}: metadata.req.files must be an array of strings"))?;
    for file in files {
        let file = file
            .as_str()
            .filter(|file| !file.is_empty())
            .ok_or_else(|| {
                format!("{owner}: metadata.req.files entries must be nonempty strings")
            })?;
        paths.push(base.join(file));
    }
    Ok(sources)
}

fn source_files(base: &Path, paths: &mut Vec<PathBuf>) -> Result<(), Box<dyn Error>> {
    let mut directories = Vec::new();
    for name in ["src", "tests", "examples", "benches"] {
        let path = base.join(name);
        match path.symlink_metadata() {
            Ok(metadata) if metadata.is_dir() => directories.push(path),
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{}: {error}", path.display()).into()),
        }
    }
    while let Some(directory) = directories.pop() {
        let entries = std::fs::read_dir(&directory)
            .map_err(|error| format!("{}: {error}", directory.display()))?;
        for entry in entries {
            let entry = entry.map_err(|error| format!("{}: {error}", directory.display()))?;
            let path = entry.path();
            let kind = entry
                .file_type()
                .map_err(|error| format!("{}: {error}", path.display()))?;
            if kind.is_dir() {
                if entry.file_name() != "target" && entry.file_name() != ".git" {
                    directories.push(path);
                }
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let is_file = if kind.is_symlink() {
                    path.metadata()
                        .map_err(|error| format!("{}: {error}", path.display()))?
                        .is_file()
                } else {
                    kind.is_file()
                };
                if is_file {
                    paths.push(path);
                }
            }
        }
    }
    Ok(())
}

struct Inputs {
    paths: Vec<PathBuf>,
    locator_root: PathBuf,
}

fn inputs(cli: &Cli) -> Result<Inputs, Box<dyn Error>> {
    let mut paths = cli.input.clone();
    let locator_root;
    if paths.is_empty() {
        let mut command = MetadataCommand::new();
        command.no_deps();
        if let Some(manifest) = &cli.manifest_path {
            command.manifest_path(manifest);
        }
        let metadata = command.exec()?;
        locator_root = metadata.workspace_root.into_std_path_buf();
        let workspace_sources = metadata_files(
            &metadata.workspace_metadata,
            &locator_root,
            "workspace",
            &mut paths,
        )?;
        let mut members: Vec<_> = metadata
            .packages
            .iter()
            .filter(|package| metadata.workspace_members.contains(&package.id))
            .collect();
        members.sort_by(|a, b| a.manifest_path.cmp(&b.manifest_path));
        let mut discovered = Vec::new();
        for member in members {
            let base = member
                .manifest_path
                .parent()
                .expect("manifest parent")
                .as_std_path();
            let package_sources = metadata_files(
                &member.metadata,
                base,
                member.manifest_path.as_str(),
                &mut paths,
            )?;
            if workspace_sources || package_sources {
                source_files(base, &mut discovered)?;
                for target in &member.targets {
                    if !target.is_custom_build() && target.src_path.extension() == Some("rs") {
                        discovered.push(target.src_path.clone().into_std_path_buf());
                    }
                }
            }
        }
        discovered.sort();
        paths.extend(discovered);
    } else {
        locator_root = std::env::current_dir()?;
    }
    if paths.is_empty() {
        return Err(
            "no requirement resources configured; set metadata.req.files, enable metadata.req.sources, or use --input".into(),
        );
    }
    let mut seen = HashSet::new();
    let mut unique = Vec::new();
    for path in paths {
        let canonical = path
            .canonicalize()
            .map_err(|error| format!("{}: {error}", path.display()))?;
        if seen.insert(canonical) {
            unique.push(path);
        }
    }
    Ok(Inputs {
        paths: unique,
        locator_root,
    })
}

fn diagnostics(errors: Vec<Diagnostic>) -> String {
    errors
        .iter()
        .map(|error| {
            let mut message = error.to_string();
            for related in &error.related {
                message.push_str(&format!("\n  related: {}", related.path.display()));
                if let Some(span) = &related.span {
                    message.push_str(&format!(":{}..{}", span.start, span.end));
                }
            }
            message
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    let inputs = inputs(&cli)?;
    let paths = inputs.paths;
    let destination = matches!(cli.command, Command::Export) && cli.output != Path::new("-");
    if destination {
        match cli.output.canonicalize() {
            Ok(output) => {
                for path in &paths {
                    if path.canonicalize()? == output {
                        return Err(format!(
                            "output {} aliases input {}",
                            cli.output.display(),
                            path.display()
                        )
                        .into());
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{}: {error}", cli.output.display()).into()),
        }
    }
    let requests = paths
        .iter()
        .map(|path| {
            let loader: &dyn ResourceLoader = match path.extension().and_then(|ext| ext.to_str()) {
                Some("toml") => &reqif_toml::TomlLoader,
                Some("rs") => &reqif_rust::RustLoader,
                Some("reqif" | "xml") => &reqif_xml::XmlLoader,
                _ => {
                    return Err(format!(
                        "{}: unknown resource extension (expected .toml, .rs, .reqif, or .xml)",
                        path.display()
                    ));
                }
            };
            Ok(LoadRequest {
                path: path.clone(),
                locator_path: path
                    .strip_prefix(&inputs.locator_root)
                    .ok()
                    .map(Path::to_path_buf),
                loader,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let jobs = cli
        .jobs
        .unwrap_or_else(|| std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN));
    let resources = load_resources(&requests, jobs).map_err(diagnostics)?;
    let store = Store::join(resources).map_err(diagnostics)?;
    match cli.command {
        Command::Check => {
            writeln!(
                io::stdout().lock(),
                "Checked {} resource(s): {} requirement object(s), {} node(s).",
                paths.len(),
                store.of_kind(ReqIfNodeKind::SpecObject).count(),
                store.nodes().count()
            )?;
        }
        Command::Export if !destination => {
            let mut stdout = io::stdout().lock();
            reqif_xml::write(&store, &mut stdout)?;
            stdout.flush()?;
        }
        Command::Export => {
            let parent = cli
                .output
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            let mut file = tempfile::NamedTempFile::new_in(parent)?;
            reqif_xml::write(&store, &mut file)?;
            file.flush()?;
            file.persist(&cli.output)?;
        }
    }
    Ok(())
}
