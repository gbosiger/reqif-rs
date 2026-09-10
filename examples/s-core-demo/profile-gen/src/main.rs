use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let input = fs::read_to_string(root.join("upstream/metamodel.yaml"))?;
    let generated = score_profile_gen::generate(&input)?;
    let output = root.join("../generated");
    fs::create_dir_all(&output)?;
    fs::write(output.join("profile.toml"), generated.profile)?;
    fs::write(output.join("macros.rs"), generated.macros)?;
    fs::write(output.join("policy.json"), generated.policy)?;
    Ok(())
}
