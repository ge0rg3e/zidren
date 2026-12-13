use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use zidren::{Mode, config, load};

#[derive(Parser)]
#[command(version, about = "Zidren Â· Rust web framework")]
struct Cli {
    #[command(subcommand)]
    command: Action,
}
#[derive(Subcommand)]
enum Action {
    /// Create a new application in a fresh directory.
    New { path: PathBuf },
    /// Compile and serve pages locally. Refresh after saving.
    Dev {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(short, long)]
        port: Option<u16>,
    },
    /// Build a standalone release executable in dist/.
    Build,
    /// Validate routes, expressions, components and styles.
    Check,
    /// Manage the SQLite database for server routes.
    Db {
        #[command(subcommand)]
        command: Database,
    },
    /// Check the local Rust toolchain.
    Doctor,
}

#[derive(Subcommand)]
enum Database {
    /// Apply pending migrations to ZIDREN_DB or .zidren/app.sqlite3.
    Migrate,
}
macro_rules! template {
    ($($file:literal),+ $(,)?)=>{
        &[$(($file,include_str!(concat!("../../../templates/minimal/",$file)))),+]
    }
}
const STARTER: &[(&str, &str)] = template![
    "zidren.toml",
    "app/routes/layout.zidren",
    "app/routes/page.zidren",
    "app/components/Card.zidren",
    "app/components/Plan.zidren",
    "app/routes/pricing/page.zidren",
    "app/routes/guide/layout.zidren",
    "app/routes/guide/[topic]/page.zidren",
    "app/routes/404.zidren",
    "app/routes/500.zidren",
    "public/layers.svg",
    "public/favicon.svg",
    "public/zidren.svg",
];

fn new(path: &Path) -> Result<()> {
    let name = path
        .file_name()
        .and_then(|v| v.to_str())
        .context("Expected a project name")?;
    ensure!(
        !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_')),
        "Use letters, numbers, - or _ in project names"
    );
    fs::create_dir(path)
        .with_context(|| format!("Cannot create {}. Choose a new directory.", path.display()))?;
    for (name, content) in STARTER {
        let file = path.join(name);
        fs::create_dir_all(file.parent().unwrap())?;
        fs::write(file, content)?;
    }
    fs::write(
        path.join("zidren.toml"),
        format!("name = \"{name}\"\nport = 3000\n"),
    )?;
    fs::write(path.join(".gitignore"), ".zidren/\ndist/\n.env\n")?;
    println!(
        "Created {}\n  cd \"{}\"\n  zidren dev",
        path.display(),
        path.display()
    );
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let root = std::env::current_dir()?;
    match Cli::parse().command {
        Action::New { path } => new(&path)?,
        Action::Db {
            command: Database::Migrate,
        } => {
            ensure!(
                zidren::has_backend(&root)?,
                "Add an app/routes/**/server.rs file first"
            );
            let path = zidren::backend(&root, Mode::Dev)?;
            ensure!(
                Command::new(path).arg("migrate").status()?.success(),
                "Migration failed"
            );
        }
        Action::Check => {
            if zidren::has_backend(&root)? {
                zidren::backend(&root, Mode::Check)?;
            }
            let site = load(&root)?;
            for route in &site.routes {
                println!("  {route}")
            }
            println!(
                "OK Â· {} routes, {} templates",
                site.routes.len(),
                site.templates.len()
            );
        }
        Action::Build => {
            let site = load(&root)?;
            let path = zidren::build(&root, &site, config(&root)?.port)?;
            println!("Built {}", path.display());
        }
        Action::Dev { host, port } => {
            let port = port.unwrap_or(config(&root)?.port);
            if zidren::has_backend(&root)? {
                let exe = zidren::backend(&root, Mode::Dev)?;
                let status = Command::new(exe)
                    .env("HOST", host)
                    .env("PORT", port.to_string())
                    .status()?;
                ensure!(status.success(), "Server stopped: {status}");
                return Ok(());
            }
            let (state, _watcher) = zidren::live(root)?;
            zidren::serve(state, &format!("{host}:{port}"), true).await?;
        }
        Action::Doctor => {
            println!("Zidren {}", env!("CARGO_PKG_VERSION"));
            for program in ["rustc", "cargo"] {
                let status = Command::new(program)
                    .arg("--version")
                    .status()
                    .with_context(|| format!("Missing {program}"))?;
                ensure!(status.success(), "{program} --version failed")
            }
        }
    }
    Ok(())
}
