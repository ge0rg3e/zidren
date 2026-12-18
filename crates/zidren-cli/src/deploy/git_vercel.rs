use super::serverless::create_config;
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::{fs, io::Write, path::Path};

/// Only the generated output branches should trigger the Vercel Git integration.
pub(super) fn init(root: &Path) -> Result<()> {
    let exported = !root.join("zidren.toml").is_file();
    let config = root.join("vercel.json");
    ensure!(
        !config.is_symlink(),
        "Refusing to edit a symlinked vercel.json"
    );
    let mut settings = if exported {
        ensure!(
            root.join("api/index.rs").is_file()
                && root.join("Cargo.toml").is_file()
                && root.join("public").is_dir(),
            "Expected a Zidren app or a Rust Vercel export"
        );
        let value: Value = serde_json::from_slice(&fs::read(&config)?)?;
        ensure!(
            value["outputDirectory"] == "public"
                && value["rewrites"].is_array()
                && value
                    .as_object()
                    .unwrap()
                    .keys()
                    .all(|k| matches!(k.as_str(), "rewrites" | "outputDirectory")),
            "Expected the original Zidren Rust export config. Existing settings were preserved."
        );
        value
    } else {
        ensure!(
            !config.try_exists()?,
            "vercel.json already exists. Back it up before switching deployment workflows."
        );
        ensure!(
            !root.join("app/serverless.mjs").exists(),
            "--prebuilt supports Rust and static sites only"
        );
        json!({})
    };
    settings["git"] = json!({"deploymentEnabled":false});
    let settings = serde_json::to_string_pretty(&settings)? + "\n";
    for folder in [".github", ".github/workflows"] {
        let path = root.join(folder);
        ensure!(
            !path.is_symlink(),
            "Refusing to create workflows through a symlink"
        );
        fs::create_dir_all(path)?;
    }
    let workflow = root.join(".github/workflows/zidren-vercel.yml");
    let contents =
        include_str!("vercel-git.yml").replace("@CLI_VERSION@", env!("CARGO_PKG_VERSION"));
    create_config(&workflow, &contents)?;
    let write = || -> Result<()> {
        if exported {
            let mut next = tempfile::NamedTempFile::new_in(root)?;
            next.write_all(settings.as_bytes())?;
            next.persist(config)?;
        } else {
            create_config(&config, &settings)?;
        }
        Ok(())
    };
    if let Err(e) = write() {
        fs::remove_file(workflow)?;
        return Err(e);
    }
    println!(
        "Prepared vercel.json and .github/workflows/zidren-vercel.yml. Set the GitHub Actions variable ZIDREN_VERCEL_ENABLED=true to enable builds. Track zidren-production in Vercel."
    );
    Ok(())
}
