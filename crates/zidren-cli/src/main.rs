mod deploy;
mod dev;
mod make;
mod tools;
mod upgrade;
use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use zidren::{Mode, config, load};

#[derive(Parser)]
#[command(name = "zidren", version, about = "Zidren · Rust web framework")]
struct Cli {
    #[command(subcommand)]
    command: Action,
}
#[derive(Subcommand)]
enum Action {
    /// Run the Zidren language server over standard input and output.
    Lsp,
    /// Create a new application in a fresh directory.
    New {
        path: Option<PathBuf>,
        #[arg(short, long)]
        interactive: bool,
        #[arg(long, value_enum, default_value = "minimal")]
        template: Template,
    },
    /// Preview dist/static on loopback.
    Preview {
        #[arg(short, long, default_value_t = 4173)]
        port: u16,
    },
    /// Report file and inline asset sizes.
    Analyze {
        #[arg(default_value = "dist/static")]
        dir: PathBuf,
    },
    /// Run a named command from [plugins] in zidren.toml.
    Plugin {
        name: String,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Serve locally and update open pages on save.
    Dev {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(short, long)]
        port: Option<u16>,
    },
    /// Build a standalone release executable in dist/.
    Build {
        /// Pre-render pages and assets into dist/static without a server.
        #[arg(long = "static")]
        static_site: bool,
    },
    /// Run application tests from tests/*.rs.
    Test {
        /// Run Python Playwright tests from tests/browser using Chromium.
        #[arg(long)]
        browser: bool,
        /// Match a substring of the file or test name.
        filter: Option<String>,
        /// Print test names without running them.
        #[arg(long)]
        list: bool,
        /// Rerun tests after source changes.
        #[arg(long, conflicts_with = "list")]
        watch: bool,
    },
    /// Format Zidren files or check formatting without writing.
    Fmt {
        #[arg(long)]
        check: bool,
        path: Option<PathBuf>,
    },
    /// Migrate zidren.toml or update the CLI from crates.io or a trusted checkout.
    Upgrade(upgrade::Options),
    /// Package a native executable or a portable Docker build context.
    Deploy(deploy::Options),
    /// Validate routes, expressions, components and styles.
    Check,
    /// Generate pages, layouts, components, APIs, Rust handlers and migrations.
    Make {
        #[command(subcommand)]
        command: make::Make,
    },
    /// List or copy editable UI components.
    Ui {
        #[command(subcommand)]
        command: make::Ui,
    },
    /// Manage local storage and the application ORM.
    Db {
        #[command(subcommand)]
        command: Database,
    },
    /// List or enqueue recurring jobs.
    Schedule {
        #[command(subcommand)]
        command: Schedule,
    },
    /// Process background jobs without starting the web server.
    Worker {
        /// Process at most one due job and exit.
        #[arg(long)]
        once: bool,
    },
    /// Show recent application and account emails captured by the local development server.
    Mail {
        /// Application directory. Defaults to the nearest enclosing Zidren project.
        path: Option<PathBuf>,
    },
    /// Check the local Rust toolchain.
    Doctor,
}

#[derive(Subcommand)]
enum Schedule {
    /// Show registered jobs, schedules and retry limits.
    List,
    /// Queue due occurrences once and exit.
    Run,
}
#[derive(Subcommand)]
enum Database {
    /// Apply migrations and load test data from database/seed.sql.
    Seed {
        /// Allow seeding the database configured by ZIDREN_DATABASE_URL.
        #[arg(long)]
        remote: bool,
    },
    /// Apply pending local and ORM migrations.
    Migrate,
    /// Test the configured ORM connection without running migrations.
    Check,
}
#[derive(Clone, Copy, clap::ValueEnum)]
enum Template {
    Minimal,
    Studio,
}
macro_rules! template {
    ($root:literal; $($file:literal),+ $(,)?)=>{
        &[$(($file,include_str!(concat!("../../../",$root,"/",$file)))),+]
    }
}
const STARTER: &[(&str, &str)] = template!["templates/minimal";
    "tests/home.rs",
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

const STUDIO: &[(&str, &str)] = template!["examples/studio";
    "tests/tasks.rs",
    "app/lib.rs",
    "app/routes/api/tasks/api.rs", "app/routes/api/tasks/[id]/api.rs",
    "app/components/TaskEditor.zidren",
    "app/routes/page.zidren", "app/routes/server.rs", "public/favicon.svg",
    "app/routes/account/page.zidren", "app/routes/account/server.rs",
    "public/sunrise.svg","database/migrations/001_tasks.sql"
];

fn new(path: &Path, template: Template) -> Result<()> {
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
    let files = match template {
        Template::Minimal => STARTER,
        Template::Studio => STUDIO,
    };
    for (name, content) in files {
        let file = path.join(name);
        fs::create_dir_all(file.parent().unwrap())?;
        fs::write(file, content)?;
    }
    let paths = match template {
        Template::Minimal => {
            "static.paths = [\"/guide/start\", \"/guide/components\", \"/guide/routing\", \"/guide/cli\"]\n"
        }
        Template::Studio => "",
    };
    fs::write(
        path.join("zidren.toml"),
        format!(
            "name = \"{name}\"\nport = 3000\nzidren_version = \"{}\"\n{paths}",
            env!("CARGO_PKG_VERSION")
        ),
    )?;
    fs::write(
        path.join(".gitignore"),
        ".zidren/\ndist/\n.env\n.env.*\n!.env.example\n",
    )?;
    println!(
        "Created {}\n  cd \"{}\"\n  zidren dev",
        path.display(),
        path.display()
    );
    Ok(())
}

fn mail_project(cwd: &Path, path: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(path) = path {
        let root = cwd.join(path);
        ensure!(
            root.join("zidren.toml").is_file(),
            "Missing zidren.toml in {}. Use zidren mail <app-directory>.",
            root.display()
        );
        return Ok(root);
    }
    cwd.ancestors()
        .find(|dir| dir.join("zidren.toml").is_file())
        .map(Path::to_owned)
        .with_context(|| {
            let command = if cwd.join("examples/studio/zidren.toml").is_file() {
                "For Studio, run zidren mail examples/studio."
            } else {
                "Run zidren mail <app-directory> or open a directory inside the application."
            };
            format!(
                "No Zidren project found in {} or its parents. {command}",
                cwd.display()
            )
        })
}

fn mail(root: &Path) -> Result<()> {
    let dir = root.join(".zidren/mail");
    let mut messages = vec![];
    if dir.try_exists()? {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if !entry.file_type()?.is_file()
                || path.extension().is_none_or(|v| v != "txt")
                || !path
                    .file_stem()
                    .and_then(|v| v.to_str())
                    .is_some_and(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
            {
                continue;
            }
            let modified = entry.metadata()?.modified()?;
            if modified.elapsed().is_ok_and(|age| age.as_secs() < 900) {
                messages.push((modified, path));
            }
        }
    }
    messages.sort();
    if messages.is_empty() {
        println!(
            "No local emails in the last 15 minutes in {}. Send a message or request a code in zidren dev.",
            dir.display()
        );
    }
    for (_, path) in messages {
        let msg = fs::read_to_string(path)?;
        println!("{}", msg.replace(|c: char| c.is_control() && c != '\n', ""));
    }
    Ok(())
}

fn main() -> Result<()> {
    let root = std::env::current_dir()?;
    let command = Cli::parse().command;
    let production = match command {
        Action::Build { .. } | Action::Deploy(_) => Some(true),
        Action::Dev { .. }
        | Action::Test { .. }
        | Action::Plugin { .. }
        | Action::Db { .. }
        | Action::Worker { .. }
        | Action::Schedule { .. }
        | Action::Check => Some(false),
        _ => None,
    };
    if let Some(production) = production
        && root.join("zidren.toml").is_file()
    {
        // SAFETY: no runtime or worker threads have been started yet.
        unsafe { zidren::load_environment(&root, production)? };
    }
    run(root, command)
}

#[tokio::main]
async fn run(root: PathBuf, command: Action) -> Result<()> {
    let build = matches!(command, Action::Build { .. });
    if build && root.join("zidren.toml").is_file() {
        tools::plugin("before_build", &[], true)?;
    }
    match command {
        Action::Lsp => zidren_lsp::serve()?,
        Action::New {
            path,
            template,
            interactive,
        } => tools::create(path, template, interactive)?,
        Action::Preview { port } => tools::preview(root.join("dist/static"), port).await?,
        Action::Analyze { dir } => tools::analyze(&dir)?,
        Action::Plugin { name, args } => tools::plugin(&name, &args, false)?,
        Action::Make { command } => make::make(&root, command)?,
        Action::Ui { command } => make::ui(&root, command)?,
        Action::Schedule { command } => {
            ensure!(
                root.join("app/schedule.rs").is_file(),
                "Run zidren make schedule first"
            );
            let path = zidren::backend(&root, Mode::Dev)?;
            let sub = match command {
                Schedule::List => "list",
                Schedule::Run => "run",
            };
            ensure!(
                Command::new(path)
                    .args(["schedule", sub])
                    .status()?
                    .success(),
                "Schedule command failed"
            );
        }
        Action::Worker { once } => {
            ensure!(
                root.join("app/jobs.rs").is_file(),
                "Run zidren make jobs first"
            );
            let path = zidren::backend(&root, Mode::Dev)?;
            let mut cmd = Command::new(path);
            cmd.arg("worker");
            if once {
                cmd.arg("--once");
            }
            ensure!(cmd.status()?.success(), "Job worker stopped");
        }
        Action::Db { command } => {
            ensure!(
                zidren::has_backend(&root)?,
                "Use auth in a template or add server.rs or api.rs under app/routes first"
            );
            ensure!(
                zidren::uses_database(&root, &load(&root)?)?,
                "This app runs without a database. Set state = \"database\" in zidren.toml to enable database commands."
            );
            let (arg, mode) = match command {
                Database::Migrate => ("migrate", Mode::Dev),
                Database::Check => ("db-check", Mode::Dev),
                Database::Seed { remote } => {
                    let external = std::env::var_os("ZIDREN_DATABASE_URL").is_some();
                    ensure!(
                        remote == external,
                        if external {
                            "ZIDREN_DATABASE_URL is set. Use --remote only for a test database."
                        } else {
                            "Set ZIDREN_DATABASE_URL before using --remote."
                        }
                    );
                    ("seed", Mode::Seed)
                }
            };
            let path = zidren::backend(&root, mode)?;
            ensure!(
                Command::new(path).arg(arg).status()?.success(),
                "Database command failed"
            );
        }
        Action::Fmt { check, path } => {
            let width = zidren_lsp::format::width(&root)?;
            let mut changed = 0;
            let path = path.unwrap_or_else(|| root.join("app"));
            ensure!(
                !path.is_file() || path.extension().is_some_and(|s| s == "zidren"),
                "Expected a .zidren file"
            );
            for file in walkdir::WalkDir::new(path)
                .follow_root_links(false)
                .sort_by_file_name()
            {
                let file = file?;
                let path = file.path();
                if file.file_type().is_file() && path.extension().is_some_and(|s| s == "zidren") {
                    let source = fs::read_to_string(path)?;
                    let next = zidren_lsp::format::document(&source, width);
                    if next != source {
                        println!("{}", path.display());
                        changed += 1;
                        if !check {
                            fs::write(path, next)?
                        }
                    }
                }
            }
            ensure!(
                !check || changed == 0,
                "Run zidren fmt to format {changed} file(s)"
            );
        }
        Action::Upgrade(options) => upgrade::run(&root, options)?,
        Action::Deploy(options) => deploy::run(&root, options)?,
        Action::Test {
            filter,
            list,
            watch,
            browser,
        } => {
            if watch {
                dev::watch_tests(&root, filter.as_deref(), browser)?;
            } else if browser {
                zidren::browser_test(&root, filter.as_deref(), list)?;
            } else {
                zidren::test(&root, filter.as_deref(), list)?;
            }
        }
        Action::Check => {
            if zidren::has_backend(&root)? {
                zidren::backend(&root, Mode::Check)?;
            }
            let site = load(&root)?;
            for route in &site.routes {
                if site.templates.contains_key(route) {
                    println!("  {route}")
                } else {
                    println!("  {route} (API)")
                }
            }
            println!(
                "OK · {} routes, {} templates",
                site.routes.len(),
                site.templates.len()
            );
        }
        Action::Build { static_site: true } => {
            let path = zidren::build_static(&root)?;
            println!("Built static site in {}", path.display());
        }
        Action::Build { static_site: false } => {
            let site = load(&root)?;
            let path = zidren::build(&root, &site, config(&root)?.port)?;
            println!("Built {}", path.display());
        }
        Action::Dev { host, port } => {
            let port = port.unwrap_or(config(&root)?.port);
            if std::env::var_os("ZIDREN_DEV_CHILD").is_none() {
                return dev::supervise(&root, &host, port);
            }
            let (state, _watcher) = zidren::live(root)?;
            zidren::serve(state, &format!("{host}:{port}"), true).await?;
        }
        Action::Mail { path } => mail(&mail_project(&root, path)?)?,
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
    if build {
        tools::plugin("after_build", &[], true)?;
    }
    Ok(())
}
