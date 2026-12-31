mod generate;

use std::{env, fs, io, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let command = args.next().ok_or_else(|| usage("missing command"))?;
    if args.next().is_some() {
        return Err(usage("unexpected argument").into());
    }

    let example = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask must be inside the S-Core example");
    let input = fs::read_to_string(example.join("upstream/metamodel.yaml"))?;
    let generated = generate::generate(&input)?;
    let output = example.join("generated");

    match command.as_str() {
        "generate" => {
            fs::create_dir_all(&output)?;
            fs::write(output.join("profile.toml"), generated.profile)?;
            fs::write(output.join("macros.rs"), generated.macros)?;
            fs::write(output.join("policy.json"), generated.policy)?;
            fs::write(output.join("rules.toml"), generated.rules)?;
        }
        "check" => {
            check(output.join("profile.toml"), &generated.profile)?;
            check(output.join("macros.rs"), &generated.macros)?;
            check(output.join("policy.json"), &generated.policy)?;
            check(output.join("rules.toml"), &generated.rules)?;
        }
        _ => return Err(usage(&format!("unknown command {command:?}")).into()),
    }
    Ok(())
}

fn check(path: impl AsRef<Path>, expected: &str) -> io::Result<()> {
    let path = path.as_ref();
    if fs::read_to_string(path)? != expected {
        return Err(io::Error::other(format!(
            "{} is stale; run `cargo run -p s-core-xtask -- generate`",
            path.display()
        )));
    }
    Ok(())
}

fn usage(message: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("{message}; usage: s-core-xtask <generate|check>"),
    )
}
