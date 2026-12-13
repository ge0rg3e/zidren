use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use notify::{RecursiveMode, Watcher};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, RwLock, mpsc},
    time::Duration,
};
use zidren::{LiveSite, config, load};

#[derive(Parser)]
#[command(version, about = "Zidren · Rust web framework")]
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
    /// Check the local Rust toolchain.
    Doctor,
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

fn compile(root: &Path) -> Result<Arc<zidren::Site>, String> {
    match load(root) {
        Ok(site) => {
            println!("Compiled {} routes", site.routes.len());
            Ok(Arc::new(site))
        }
        Err(e) => {
            eprintln!("{e:#}");
            Err(format!("{e:#}"))
        }
    }
}
fn watch(root: PathBuf, state: LiveSite) -> Result<notify::RecommendedWatcher> {
    let (tx, rx) = mpsc::channel();
    let mut watcher =
        notify::recommended_watcher(move |result: notify::Result<notify::Event>| match result {
            Ok(event)
                if !event.kind.is_access()
                    && event.paths.iter().any(|p| {
                        p.ends_with("zidren.toml")
                            || p.extension().is_some_and(|s| s == "zidren")
                            || p.components().any(|part| part.as_os_str() == "public")
                    }) =>
            {
                let _ = tx.send(());
            }
            Err(e) => eprintln!("File watcher: {e}"),
            _ => (),
        })?;
    watcher.watch(&root, RecursiveMode::NonRecursive)?;
    for folder in ["app", "public"] {
        let dir = root.join(folder);
        if dir.is_dir() {
            watcher.watch(&dir, RecursiveMode::Recursive)?;
        }
    }
    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            std::thread::sleep(Duration::from_millis(100));
            while rx.try_recv().is_ok() {}
            let next = compile(&root);
            *state.write().unwrap() = next;
        }
    });
    Ok(watcher)
}

#[tokio::main]
async fn main() -> Result<()> {
    let root = std::env::current_dir()?;
    match Cli::parse().command {
        Action::New { path } => new(&path)?,
        Action::Check => {
            let site = load(&root)?;
            for route in &site.routes {
                println!("  {route}")
            }
            println!(
                "OK · {} routes, {} templates",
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
            let state = Arc::new(RwLock::new(compile(&root)));
            let _watcher = watch(root, state.clone())?;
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
