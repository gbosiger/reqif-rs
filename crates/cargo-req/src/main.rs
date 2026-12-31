mod query;
mod snapshot;

use std::{
    collections::HashSet,
    error::Error,
    io::{self, Write},
    num::NonZeroUsize,
    path::{Path, PathBuf},
    process::ExitCode,
};

use cargo_metadata::{MetadataCommand, Package};
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum, error::ErrorKind};
use reqif_core::{
    loader::{LoadRequest, ResourceLoader, load_resources},
    model::kinds::ReqIfNodeKind,
    store::{Diagnostic, Location, Store},
};

#[derive(Parser)]
#[command(
    name = "cargo req",
    version,
    about = "Check, export, index, and query project requirements"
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
    /// Package whose requirement document to load; repeat to select multiple roots.
    #[arg(short = 'p', long, global = true, value_name = "PACKAGE")]
    package: Vec<String>,
    /// Load every package marked metadata.req.root = true as a separate document.
    #[arg(long, global = true)]
    workspace: bool,
    /// Export format.
    #[arg(long, global = true, value_enum, default_value = "xml")]
    format: Format,
    /// Export or index destination; '-' writes XML to stdout for export only.
    #[arg(long, global = true, default_value = "-", value_name = "PATH")]
    output: PathBuf,
}

#[derive(Subcommand)]
enum Command {
    /// Load and validate all project requirements.
    Check,
    /// Load, validate, and export the merged document.
    Export,
    /// Write a local SQLite index of the selected validated documents.
    Index,
    /// Read a previously built index without loading the project.
    Query(query::QueryArgs),
    /// Load the document and run one Lua script without metadata policies.
    Lua {
        #[arg(value_name = "SCRIPT")]
        script: PathBuf,
        /// Read JSON data into reqif.data for this script.
        #[arg(long, value_name = "JSON")]
        data: Option<PathBuf>,
    },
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
    // subcommands. Collect repeatable options at both levels explicitly.
    let mut command = Cli::command();
    for name in ["input", "package"] {
        command = command.mut_arg(name, |arg| arg.global(false));
        let arg = command
            .get_arguments()
            .find(|arg| arg.get_id() == name)
            .unwrap()
            .clone();
        command = command.mut_subcommands(|subcommand| subcommand.arg(arg.clone()));
    }
    let matches = command
        .try_get_matches_from_mut(args)
        .unwrap_or_else(|error| error.exit());
    let mut cli = Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
    if let Some((_, subcommand)) = matches.subcommand()
        && let Some(inputs) = subcommand.get_many::<PathBuf>("input")
    {
        cli.input.extend(inputs.cloned());
    }
    if let Some((_, subcommand)) = matches.subcommand()
        && let Some(packages) = subcommand.get_many::<String>("package")
    {
        cli.package.extend(packages.cloned());
    }
    // Validate the merged selectors, including conflicts across command levels.
    let mut selectors = [
        (!cli.input.is_empty(), "--input"),
        (!cli.package.is_empty(), "--package"),
        (cli.workspace, "--workspace"),
    ]
    .into_iter()
    .filter_map(|(selected, name)| selected.then_some(name));
    if let (Some(first), Some(second)) = (selectors.next(), selectors.next()) {
        command
            .error(
                ErrorKind::ArgumentConflict,
                format!("the argument '{first}' cannot be used with '{second}'"),
            )
            .exit();
    }
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[derive(Default)]
struct ReqMetadata {
    files: Vec<String>,
    policies: Vec<PolicyInput>,
    sources: bool,
    root: bool,
    includes: Vec<String>,
    source_hierarchy: bool,
}

#[derive(Clone)]
enum PolicyInput {
    Lua {
        script: PathBuf,
        data: Option<PathBuf>,
    },
    Rules(PathBuf),
}

impl PolicyInput {
    fn parse(value: &serde_json::Value, owner: &str) -> Result<Self, Box<dyn Error>> {
        let path = |value: &serde_json::Value| {
            value
                .as_str()
                .filter(|path| !path.is_empty())
                .map(PathBuf::from)
        };
        if let Some(script) = path(value) {
            return Ok(Self::Lua { script, data: None });
        }
        if let Some(fields) = value.as_object() {
            if fields.len() == 1
                && let Some(rules) = fields.get("rules").and_then(path)
            {
                return Ok(Self::Rules(rules));
            }
            if fields.len() == 2
                && let Some(script) = fields.get("script").and_then(path)
                && let Some(data) = fields.get("data").and_then(path)
            {
                return Ok(Self::Lua {
                    script,
                    data: Some(data),
                });
            }
        }
        Err(format!(
            "{owner}: metadata.req.policies entries must be a nonempty Lua path, a script/data table, or a rules table"
        ).into())
    }

    fn relative_to(&self, base: &Path) -> Self {
        match self {
            Self::Lua { script, data } => Self::Lua {
                script: base.join(script),
                data: data.as_ref().map(|path| base.join(path)),
            },
            Self::Rules(path) => Self::Rules(base.join(path)),
        }
    }

    fn paths(&self) -> impl Iterator<Item = &PathBuf> {
        let (file, data) = match self {
            Self::Lua { script, data } => (script, data.as_ref()),
            Self::Rules(path) => (path, None),
        };
        std::iter::once(file).chain(data)
    }
}

fn metadata_req(metadata: &serde_json::Value, owner: &str) -> Result<ReqMetadata, Box<dyn Error>> {
    let Some(req) = metadata.get("req") else {
        return Ok(ReqMetadata::default());
    };
    let req = req
        .as_object()
        .ok_or_else(|| format!("{owner}: metadata.req must be a table"))?;
    if req.keys().any(|key| {
        ![
            "files",
            "policies",
            "sources",
            "root",
            "includes",
            "source-hierarchy",
        ]
        .contains(&key.as_str())
    }) {
        return Err(format!("{owner}: unknown metadata.req field").into());
    }
    let sources = match req.get("sources") {
        None => false,
        Some(value) => value
            .as_bool()
            .ok_or_else(|| format!("{owner}: metadata.req.sources must be a boolean"))?,
    };
    let strings = |name: &str| -> Result<Vec<String>, Box<dyn Error>> {
        let Some(values) = req.get(name) else {
            return Ok(Vec::new());
        };
        let values = values
            .as_array()
            .ok_or_else(|| format!("{owner}: metadata.req.{name} must be an array of strings"))?;
        values
            .iter()
            .map(|value| {
                value
                    .as_str()
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
                    .ok_or_else(|| {
                        format!("{owner}: metadata.req.{name} entries must be nonempty strings")
                            .into()
                    })
            })
            .collect()
    };
    let files = strings("files")?;
    let policies = match req.get("policies") {
        None => Vec::new(),
        Some(value) => value
            .as_array()
            .ok_or_else(|| format!("{owner}: metadata.req.policies must be an array"))?
            .iter()
            .map(|value| PolicyInput::parse(value, owner))
            .collect::<Result<_, _>>()?,
    };
    if req.get("files").is_none()
        && !sources
        && req.get("root").is_none()
        && req.get("includes").is_none()
        && req.get("policies").is_none()
        && req.get("source-hierarchy").is_none()
    {
        return Err(format!("{owner}: metadata.req.files must be an array of strings").into());
    }
    let boolean = |name: &str| -> Result<bool, Box<dyn Error>> {
        match req.get(name) {
            None => Ok(false),
            Some(value) => value
                .as_bool()
                .ok_or_else(|| format!("{owner}: metadata.req.{name} must be a boolean").into()),
        }
    };
    let includes = strings("includes")?;
    Ok(ReqMetadata {
        files,
        policies,
        sources,
        root: boolean("root")?,
        includes,
        source_hierarchy: boolean("source-hierarchy")?,
    })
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

struct DocumentInputs {
    paths: Vec<PathBuf>,
    packages: std::collections::HashMap<PathBuf, String>,
    policies: Vec<PolicyInput>,
    name: String,
    source_hierarchy: bool,
}

struct Inputs {
    documents: Vec<DocumentInputs>,
    locator_root: PathBuf,
}

fn add_package_files(
    package: &Package,
    req: &ReqMetadata,
    scan_sources: bool,
    paths: &mut Vec<PathBuf>,
    discovered: &mut Vec<(PathBuf, String)>,
    packages: &mut std::collections::HashMap<PathBuf, String>,
    policies: &mut Vec<PolicyInput>,
) -> Result<(), Box<dyn Error>> {
    let base = package
        .manifest_path
        .parent()
        .expect("manifest parent")
        .as_std_path();
    for path in req.files.iter().map(|file| base.join(file)) {
        packages
            .entry(path.clone())
            .or_insert_with(|| package.name.to_string());
        paths.push(path);
    }
    policies.extend(req.policies.iter().map(|policy| policy.relative_to(base)));
    if scan_sources {
        let mut member_sources = Vec::new();
        source_files(base, &mut member_sources)?;
        for target in &package.targets {
            if !target.is_custom_build() && target.src_path.extension() == Some("rs") {
                member_sources.push(target.src_path.clone().into_std_path_buf());
            }
        }
        discovered.extend(
            member_sources
                .into_iter()
                .map(|path| (path, package.name.to_string())),
        );
    }
    Ok(())
}

fn unique_paths(paths: Vec<PathBuf>) -> Result<Vec<PathBuf>, Box<dyn Error>> {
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
    Ok(unique)
}

fn root_document(
    root: &Package,
    configs: &std::collections::HashMap<String, ReqMetadata>,
    packages: &std::collections::HashMap<String, &Package>,
    workspace_policies: &[PolicyInput],
    workspace_sources: bool,
) -> Result<DocumentInputs, Box<dyn Error>> {
    struct Collected {
        paths: Vec<PathBuf>,
        discovered: Vec<(PathBuf, String)>,
        packages: std::collections::HashMap<PathBuf, String>,
        policies: Vec<PolicyInput>,
        workspace_sources: bool,
    }

    fn visit(
        name: &str,
        configs: &std::collections::HashMap<String, ReqMetadata>,
        packages: &std::collections::HashMap<String, &Package>,
        stack: &mut Vec<String>,
        visited: &mut HashSet<String>,
        collected: &mut Collected,
    ) -> Result<(), Box<dyn Error>> {
        if stack.iter().any(|item| item == name) {
            return Err(format!(
                "metadata.req.includes cycle: {}",
                stack
                    .iter()
                    .chain(std::iter::once(&name.to_owned()))
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" -> ")
            )
            .into());
        }
        if !visited.insert(name.to_owned()) {
            return Ok(());
        }
        let package = packages.get(name).expect("validated package name");
        let config = configs.get(name).expect("validated package config");
        add_package_files(
            package,
            config,
            collected.workspace_sources || config.sources,
            &mut collected.paths,
            &mut collected.discovered,
            &mut collected.packages,
            &mut collected.policies,
        )?;
        stack.push(name.to_owned());
        let mut includes = HashSet::new();
        for include in &config.includes {
            if !includes.insert(include) {
                return Err(
                    format!("{name}: duplicate metadata.req.includes entry {include}").into(),
                );
            }
            if !packages.contains_key(include) {
                return Err(format!(
                    "{name}: metadata.req.includes references missing workspace package {include}"
                )
                .into());
            }
            visit(include, configs, packages, stack, visited, collected)?;
        }
        stack.pop();
        Ok(())
    }
    let mut collected = Collected {
        paths: Vec::new(),
        discovered: Vec::new(),
        packages: std::collections::HashMap::new(),
        policies: workspace_policies.to_vec(),
        workspace_sources,
    };
    visit(
        root.name.as_str(),
        configs,
        packages,
        &mut Vec::new(),
        &mut HashSet::new(),
        &mut collected,
    )?;
    collected
        .discovered
        .sort_by(|(left, _), (right, _)| left.cmp(right));
    for (path, package) in collected.discovered {
        collected.packages.entry(path.clone()).or_insert(package);
        collected.paths.push(path);
    }
    Ok(DocumentInputs {
        paths: unique_paths(collected.paths)?,
        packages: collected.packages,
        policies: collected.policies,
        name: root.name.to_string(),
        source_hierarchy: configs[root.name.as_str()].source_hierarchy,
    })
}

fn inputs(cli: &Cli) -> Result<Inputs, Box<dyn Error>> {
    if !cli.input.is_empty() {
        return Ok(Inputs {
            documents: vec![DocumentInputs {
                paths: unique_paths(cli.input.clone())?,
                packages: std::collections::HashMap::new(),
                policies: Vec::new(),
                name: "input".to_owned(),
                source_hierarchy: false,
            }],
            locator_root: std::env::current_dir()?,
        });
    }
    let locator_root;
    {
        let mut command = MetadataCommand::new();
        command.no_deps();
        if let Some(manifest) = &cli.manifest_path {
            command.manifest_path(manifest);
        }
        let metadata = command.exec()?;
        locator_root = metadata.workspace_root.into_std_path_buf();
        let workspace_req = metadata_req(&metadata.workspace_metadata, "workspace")?;
        let workspace_policies: Vec<_> = workspace_req
            .policies
            .iter()
            .map(|policy| policy.relative_to(&locator_root))
            .collect();
        let mut members: Vec<_> = metadata
            .packages
            .iter()
            .filter(|package| metadata.workspace_members.contains(&package.id))
            .collect();
        members.sort_by(|a, b| a.manifest_path.cmp(&b.manifest_path));
        let mut configs = std::collections::HashMap::new();
        let mut packages = std::collections::HashMap::new();
        for member in &members {
            configs.insert(
                member.name.to_string(),
                metadata_req(&member.metadata, member.manifest_path.as_str())?,
            );
            if packages.insert(member.name.to_string(), *member).is_some() {
                return Err("duplicate workspace package name".into());
            }
        }
        let roots: Vec<_> = if !cli.package.is_empty() {
            let mut seen = HashSet::new();
            cli.package
                .iter()
                .map(|name| {
                    if !seen.insert(name) {
                        return Err(format!("duplicate selected package {name}").into());
                    }
                    packages
                        .get(name.as_str())
                        .copied()
                        .ok_or_else(|| format!("unknown workspace package {name}").into())
                })
                .collect::<Result<_, Box<dyn Error>>>()?
        } else {
            let marked: Vec<_> = members
                .iter()
                .copied()
                .filter(|package| configs[package.name.as_str()].root)
                .collect();
            if cli.workspace {
                marked
            } else if marked.len() > 1 {
                return Err("multiple metadata.req.root packages; select one with --package or all with --workspace".into());
            } else {
                marked
            }
        };
        if !roots.is_empty() {
            let documents = roots
                .into_iter()
                .map(|root| {
                    root_document(
                        root,
                        &configs,
                        &packages,
                        &workspace_policies,
                        workspace_req.sources,
                    )
                })
                .collect::<Result<Vec<_>, _>>()?;
            if documents.iter().any(|document| document.paths.is_empty()) {
                return Err("no requirement resources configured for selected package".into());
            }
            return Ok(Inputs {
                documents,
                locator_root,
            });
        }
        // No roots preserves the original workspace-wide aggregate discovery.
        let mut paths: Vec<_> = workspace_req
            .files
            .iter()
            .map(|file| locator_root.join(file))
            .collect();
        let mut package_paths = std::collections::HashMap::new();
        for path in &paths {
            package_paths.insert(path.clone(), "workspace".to_owned());
        }
        let mut discovered = Vec::new();
        let mut policies = workspace_policies;
        for member in &members {
            let config = &configs[member.name.as_str()];
            let base = member
                .manifest_path
                .parent()
                .expect("manifest parent")
                .as_std_path();
            for path in config.files.iter().map(|file| base.join(file)) {
                package_paths
                    .entry(path.clone())
                    .or_insert_with(|| member.name.to_string());
                paths.push(path);
            }
            policies.extend(
                config
                    .policies
                    .iter()
                    .map(|policy| policy.relative_to(base)),
            );
            if workspace_req.sources || config.sources {
                let mut member_sources = Vec::new();
                source_files(base, &mut member_sources)?;
                for target in &member.targets {
                    if !target.is_custom_build() && target.src_path.extension() == Some("rs") {
                        member_sources.push(target.src_path.clone().into_std_path_buf());
                    }
                }
                discovered.extend(
                    member_sources
                        .into_iter()
                        .map(|path| (path, member.name.to_string())),
                );
            }
        }
        discovered.sort_by(|(left, _), (right, _)| left.cmp(right));
        for (path, package) in discovered {
            package_paths.entry(path.clone()).or_insert(package);
            paths.push(path);
        }
        let paths = unique_paths(paths)?;
        if paths.is_empty() {
            return Err("no requirement resources configured; set metadata.req.files, enable metadata.req.sources, or use --input".into());
        }
        Ok(Inputs {
            documents: vec![DocumentInputs {
                paths,
                packages: package_paths,
                policies,
                name: "workspace".to_owned(),
                source_hierarchy: workspace_req.source_hierarchy,
            }],
            locator_root,
        })
    }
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

fn run_lua_policy(
    store: &Store,
    path: &Path,
    data: Option<&Path>,
    allow_print: bool,
) -> Result<bool, Box<dyn Error>> {
    let script =
        std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let policy =
        reqif_lua::LuaPolicy::new(path.display().to_string(), script).with_print(allow_print);
    let diagnostics = if let Some(data) = data {
        let json = std::fs::read_to_string(data)
            .map_err(|error| format!("{}: {error}", data.display()))?;
        policy
            .run_with_json(store, &json)
            .map_err(|error| format!("{}: {error}", data.display()))?
    } else {
        policy.run(store)?
    };
    let mut failed = false;
    for diagnostic in diagnostics {
        let error = diagnostic.severity == reqif_lua::Severity::Error;
        failed |= error;
        PolicyReport {
            error,
            rule: &diagnostic.rule,
            subject: diagnostic.subject.as_deref(),
            message: &diagnostic.message,
            location: diagnostic.location.as_ref(),
            related: &diagnostic.related,
        }
        .emit(path);
    }
    Ok(failed)
}

fn run_rule_policy(store: &Store, path: &Path) -> Result<bool, Box<dyn Error>> {
    let input =
        std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let config_error = |error| format!("{}: policy configuration: {error}", path.display());
    let rules = reqif_policy::parse_toml(&input).map_err(config_error)?;
    let diagnostics = reqif_policy::evaluate(store, &rules).map_err(config_error)?;
    let mut failed = false;
    for diagnostic in diagnostics {
        let error = diagnostic.severity == reqif_policy::Severity::Error;
        failed |= error;
        PolicyReport {
            error,
            rule: &diagnostic.rule,
            subject: Some(&diagnostic.subject),
            message: &diagnostic.message,
            location: Some(&diagnostic.location),
            related: &diagnostic.related,
        }
        .emit(path);
    }
    Ok(failed)
}

struct PolicyReport<'a> {
    error: bool,
    rule: &'a str,
    subject: Option<&'a str>,
    message: &'a str,
    location: Option<&'a Location>,
    related: &'a [Location],
}

impl PolicyReport<'_> {
    fn emit(&self, path: &Path) {
        let severity = if self.error { "error" } else { "warning" };
        let mut at = String::new();
        if let Some(location) = self.location {
            at.push_str(&format!("{}", location.path.display()));
            if let Some(span) = &location.span {
                at.push_str(&format!(":{}..{}", span.start, span.end));
            }
            at.push_str(": ");
        }
        eprintln!(
            "{}: {at}{severity}[{}]{}: {}",
            path.display(),
            self.rule,
            self.subject
                .map(|subject| format!(" {subject}"))
                .unwrap_or_default(),
            self.message
        );
        for related in self.related {
            let span = related
                .span
                .as_ref()
                .map(|span| format!(":{}..{}", span.start, span.end))
                .unwrap_or_default();
            eprintln!("  related: {}{span}", related.path.display());
        }
    }
}

fn reject_output_alias(output: &Path, input_paths: &[&PathBuf]) -> Result<(), Box<dyn Error>> {
    let canonical = match output.canonicalize() {
        Ok(canonical) => canonical,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("{}: {error}", output.display()).into()),
    };
    for input in input_paths {
        if input.canonicalize()? == canonical {
            return Err(format!(
                "output {} aliases input {}",
                output.display(),
                input.display()
            )
            .into());
        }
    }
    Ok(())
}

fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    if let Command::Query(args) = cli.command {
        if cli.manifest_path.is_some()
            || cli.jobs.is_some()
            || !cli.input.is_empty()
            || !cli.package.is_empty()
            || cli.workspace
            || cli.output != Path::new("-")
        {
            return Err(
                "query takes an index and optional document, not project loading or output options"
                    .into(),
            );
        }
        return query::run(args, io::stdout().lock());
    }
    let indexing = matches!(&cli.command, Command::Index);
    if indexing && cli.output == Path::new("-") {
        return Err(
            "index requires --output FILE; a SQLite index cannot be written to stdout".into(),
        );
    }
    let inputs = inputs(&cli)?;
    let destination = matches!(&cli.command, Command::Export) && cli.output != Path::new("-");
    if matches!(&cli.command, Command::Export) && inputs.documents.len() > 1 && !destination {
        return Err(
            "cannot export multiple document roots to stdout; specify an output directory".into(),
        );
    }
    if destination && inputs.documents.len() > 1 && !cli.output.is_dir() {
        return Err(format!(
            "multi-root export output {} must be an existing directory",
            cli.output.display()
        )
        .into());
    }
    let all_paths: Vec<_> = inputs
        .documents
        .iter()
        .flat_map(|document| {
            document
                .paths
                .iter()
                .chain(document.policies.iter().flat_map(PolicyInput::paths))
        })
        .collect();
    if indexing || (destination && inputs.documents.len() == 1) {
        reject_output_alias(&cli.output, &all_paths)?;
    }
    let jobs = cli
        .jobs
        .unwrap_or_else(|| std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN));
    let stores = inputs.documents.iter().map(|document| {
        let requests = document.paths.iter().map(|path| {
            let loader: &dyn ResourceLoader = match path.extension().and_then(|ext| ext.to_str()) {
                Some("toml") => &reqif_toml::TomlLoader,
                Some("yaml" | "yml") => &reqif_yaml::YamlLoader,
                Some("md") => &reqif_md::MarkdownLoader,
                Some("rs") => &reqif_rust::RustLoader,
                Some("reqif" | "xml") => &reqif_xml::XmlLoader,
                _ => return Err(format!("{}: unknown resource extension (expected .toml, .yaml, .yml, .md, .rs, .reqif, or .xml)", path.display())),
            };
            Ok(LoadRequest { path: path.clone(), locator_path: path.strip_prefix(&inputs.locator_root).ok().map(Path::to_path_buf), loader })
        }).collect::<Result<Vec<_>, String>>()?;
        let resources = load_resources(&requests, jobs).map_err(diagnostics)?;
        let mut resources: Vec<_> = resources
            .into_iter()
            .zip(&document.paths)
            .filter_map(|(mut resource, path)| {
                let marker_free = matches!(
                    path.extension().and_then(|ext| ext.to_str()),
                    Some("rs" | "md")
                ) && !resource.has_authoring_declarations();
                if !marker_free {
                    let kind = match path.extension().and_then(|ext| ext.to_str()) {
                        Some("rs") => Some(reqif_core::authoring::SourceResourceKind::Rust),
                        Some("toml") => Some(reqif_core::authoring::SourceResourceKind::Toml),
                        Some("yaml" | "yml") => {
                            Some(reqif_core::authoring::SourceResourceKind::Yaml)
                        }
                        Some("md") => Some(reqif_core::authoring::SourceResourceKind::Markdown),
                        _ => None,
                    };
                    if let Some(kind) = kind {
                        resource.set_source_origin(reqif_core::authoring::SourceResource {
                            package: document
                                .packages
                                .get(path)
                                .cloned()
                                .unwrap_or_else(|| document.name.clone()),
                            kind,
                            path: path
                                .strip_prefix(&inputs.locator_root)
                                .unwrap_or(path)
                                .to_string_lossy()
                                .into_owned(),
                        });
                    }
                }
                (!marker_free).then_some(resource)
            })
            .collect();
        if document.source_hierarchy {
            let first = resources
                .first_mut()
                .ok_or("source hierarchy requires at least one loaded resource")?;
            first.request_source_hierarchy(reqif_core::authoring::SourceHierarchy {
                name: document.name.clone(),
            });
        }
        let store = Store::join(resources).map_err(diagnostics)?;
        let resource_count = store.sources().len();
        Ok::<_, Box<dyn Error>>((
            store,
            document,
            resource_count,
        ))
    }).collect::<Result<Vec<_>, _>>()?;
    let mut policy_counts = vec![(0, 0); stores.len()];
    let mut lua_failed = false;
    let mut rules_failed = false;
    match &cli.command {
        Command::Lua { script, data } => {
            for (store, _, _) in &stores {
                lua_failed |= run_lua_policy(store, script, data.as_deref(), true)?;
            }
        }
        Command::Check | Command::Export | Command::Index => {
            for (index, (store, document, _)) in stores.iter().enumerate() {
                for policy in &document.policies {
                    match policy {
                        PolicyInput::Lua { script, data } => {
                            policy_counts[index].0 += 1;
                            lua_failed |= run_lua_policy(store, script, data.as_deref(), false)?;
                        }
                        PolicyInput::Rules(path) => {
                            policy_counts[index].1 += 1;
                            rules_failed |= run_rule_policy(store, path)?;
                        }
                    }
                }
            }
        }
        Command::Query(_) => unreachable!("query runs without loading documents"),
    }
    if rules_failed {
        return Err("declarative policy validation failed".into());
    }
    if lua_failed {
        return Err("Lua policy validation failed".into());
    }

    match cli.command {
        Command::Check => {
            for (index, (store, document, resource_count)) in stores.into_iter().enumerate() {
                let (lua_count, rule_count) = policy_counts[index];
                let mut policy_summary = String::new();
                if lua_count != 0 {
                    policy_summary.push_str(&format!(", {lua_count} Lua policy script(s)"));
                }
                if rule_count != 0 {
                    policy_summary.push_str(&format!(", {rule_count} declarative policy file(s)"));
                }
                policy_summary.push('.');
                if inputs.documents.len() == 1 {
                    writeln!(
                        io::stdout().lock(),
                        "Checked {} resource(s): {} requirement object(s), {} node(s){}",
                        resource_count,
                        store.of_kind(ReqIfNodeKind::SpecObject).count(),
                        store.nodes().count(),
                        policy_summary,
                    )?;
                } else {
                    writeln!(
                        io::stdout().lock(),
                        "Checked {} ({} resource(s)): {} requirement object(s), {} node(s){}",
                        document.name,
                        resource_count,
                        store.of_kind(ReqIfNodeKind::SpecObject).count(),
                        store.nodes().count(),
                        policy_summary,
                    )?;
                }
            }
        }
        Command::Export if !destination => {
            let mut stdout = io::stdout().lock();
            reqif_xml::write(&stores[0].0, &mut stdout)?;
            stdout.flush()?;
        }
        Command::Export => {
            let mut staged = Vec::with_capacity(stores.len());
            for (store, document, _) in stores {
                let output = if inputs.documents.len() > 1 {
                    cli.output.join(format!("{}.reqif", document.name))
                } else {
                    cli.output.clone()
                };
                reject_output_alias(&output, &all_paths)?;
                let parent = output
                    .parent()
                    .filter(|parent| !parent.as_os_str().is_empty())
                    .unwrap_or(Path::new("."));
                let mut file = tempfile::NamedTempFile::new_in(parent)?;
                {
                    let mut buffered = io::BufWriter::with_capacity(64 * 1024, file.as_file_mut());
                    reqif_xml::write(&store, &mut buffered)?;
                    buffered.flush()?;
                }
                staged.push((file.into_temp_path(), output));
            }
            for (file, output) in staged {
                file.persist(output)?;
            }
        }
        Command::Index => {
            snapshot::write(
                &cli.output,
                &inputs.locator_root,
                stores
                    .iter()
                    .map(|(store, document, _)| (document.name.as_str(), store)),
            )?;
            writeln!(
                io::stdout().lock(),
                "Indexed {} document(s) to {}.",
                stores.len(),
                cli.output.display(),
            )?;
        }
        Command::Lua { .. } => {}
        Command::Query(_) => unreachable!("query runs without loading documents"),
    }
    Ok(())
}
