use anyhow::{Context, Result, bail, ensure};
use clap::Subcommand;
use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Subcommand)]
pub enum Make {
    /// Create an HTTP integration test in tests/.
    Test { name: String },
    /// Add a page at a path such as posts/[id].
    Page { route: String },
    /// Add a route layout with a slot.
    Layout { route: String },
    /// Attach a Rust loader and action handler to an existing page.
    Server { route: String },
    /// Create a JSON endpoint at a path such as api/tasks/[id].
    Api { route: String },
    /// Add a PascalCase component.
    Component { name: String },
    /// Add an email template in app/emails with dynamic props.
    Mail {
        #[arg(default_value = "welcome")]
        name: String,
    },
    /// Add a background job handler in app/jobs.rs.
    Jobs,
    /// Define recurring jobs in app/schedule.rs.
    Schedule,
    /// Create a numbered SQL migration.
    Migration {
        name: String,
        /// Target the application's ORM instead of local SQLite storage.
        #[arg(long)]
        orm: bool,
    },
}

#[derive(Subcommand)]
pub enum Ui {
    /// Show the available component names.
    List,
    /// Copy the components into app/components.
    Add {
        #[arg(required = true)]
        names: Vec<String>,
    },
}

macro_rules! kit {
    ($($name:literal),+)=>{&[$(($name,include_str!(concat!("../../../examples/playground/app/components/",$name,".zidren")))),+]}
}
const KIT: &[(&str, &str)] = kit!["Button", "Panel", "Field", "Alert", "Switch", "Disclosure"];

fn write(root: &Path, path: &Path, source: &str) -> Result<()> {
    let parent = path.parent().unwrap();
    let mut dir = root.to_owned();
    for piece in parent.strip_prefix(root)? {
        dir.push(piece);
        if !dir.exists() {
            fs::create_dir(&dir)?
        }
        ensure!(
            dir.canonicalize()?.starts_with(root.canonicalize()?),
            "Path outside project"
        );
    }
    let mut file = File::create_new(path).with_context(|| {
        format!(
            "Cannot create {}. Existing files are preserved.",
            path.display()
        )
    })?;
    file.write_all(source.as_bytes())?;
    println!("Created {}", path.strip_prefix(root)?.display());
    Ok(())
}

pub fn ui(root: &Path, command: Ui) -> Result<()> {
    match command {
        Ui::List => {
            for (name, _) in KIT {
                println!("{name}")
            }
        }
        Ui::Add { names } => {
            zidren::config(root)?;
            let mut selected = std::collections::BTreeMap::new();
            for name in names {
                let Some((name, source)) = KIT.iter().find(|(k, _)| k.eq_ignore_ascii_case(&name))
                else {
                    bail!("Unknown component '{name}'. Run zidren ui list.")
                };
                let path = root.join("app/components").join(format!("{name}.zidren"));
                ensure!(!path.exists(), "{} already exists", path.display());
                selected.insert(path, *source);
            }
            for (file, source) in selected {
                write(root, &file, source)?
            }
        }
    }
    Ok(())
}

fn identifier(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
fn folder(root: &Path, route: &str) -> Result<PathBuf> {
    let mut dir = root.join("app/routes");
    if route == "/" {
        return Ok(dir);
    }
    for part in route.trim_matches('/').split('/') {
        let valid = if let Some(key) = part.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
            identifier(key) && !key.as_bytes()[0].is_ascii_digit()
        } else {
            let name = part
                .strip_prefix('(')
                .and_then(|s| s.strip_suffix(')'))
                .unwrap_or(part);
            identifier(&name.replace('-', "_"))
        };
        ensure!(valid, "Expected a route such as / or posts/[id]");
        dir.push(part);
    }
    Ok(dir)
}
pub fn make(root: &Path, cmd: Make) -> Result<()> {
    zidren::config(root)?;
    match cmd {
        Make::Test { name } => {
            ensure!(
                identifier(&name),
                "Use letters, digits and underscores for the test name"
            );
            write(
                root,
                &root.join("tests").join(format!("{name}.rs")),
                include_str!("../../../templates/minimal/tests/home.rs"),
            )
        }
        Make::Schedule => {
            ensure!(
                root.join("app/jobs.rs").is_file(),
                "Run zidren make jobs first"
            );
            write(
                root,
                &root.join("app/schedule.rs"),
                r#"use zidren_actions::{Result, Schedule, json};

pub fn schedule(plan: &mut Schedule) -> Result<()> {
    plan.job("count_words", json!({"text": "Hello Zidren"})).every(60)
}
"#,
            )
        }
        Make::Mail { name } => {
            ensure!(
                zidren::runtime::MailTemplate::valid_name(&name),
                "Use 1 to 64 letters, digits, hyphens or underscores for the template name"
            );
            write(
                root,
                &root.join("app/emails").join(format!("{name}.zidren")),
                include_str!("../../../examples/mail/app/emails/welcome.zidren"),
            )?;
            println!("Preview in zidren dev at /_zidren/mail/{name}");
            Ok(())
        }
        Make::Jobs => write(
            root,
            &root.join("app/jobs.rs"),
            r#"use zidren_actions::{HttpContext, Data, Job, Result, invalid, json};

pub fn handle(_ctx: &HttpContext, job: &Job) -> Result<Data> {
    match job.name.as_str() {
        "count_words" => {
            let text = job.payload["text"].as_str().ok_or_else(|| invalid("Missing text."))?;
            Ok(json!({"words": text.split_whitespace().count()}))
        }
        _ => Err(invalid("Unknown job.")),
    }
}
"#,
        ),
        Make::Page { route } => {
            let dir = folder(root, &route)?;
            ensure!(
                !dir.join("page.md").exists(),
                "A Markdown page already handles this path"
            );
            ensure!(
                !dir.join("api.rs").exists(),
                "An API already handles this path"
            );
            write(
                root,
                &dir.join("page.zidren"),
                "<main>\n  <h1>New page</h1>\n</main>\n",
            )
        }
        Make::Api { route } => {
            let dir = folder(root, &route)?;
            ensure!(
                !dir.join("page.zidren").exists() && !dir.join("page.md").exists(),
                "A page already handles this path"
            );
            write(
                root,
                &dir.join("api.rs"),
                r#"use zidren_actions::{HttpContext, Data, Result, json};

pub fn get(ctx: &HttpContext) -> Result<Data> {
    Ok(json!({"ok": true, "params": ctx.params}))
}
"#,
            )
        }
        Make::Layout { route } => write(
            root,
            &folder(root, &route)?.join("layout.zidren"),
            "<section>\n  <slot />\n</section>\n",
        ),
        Make::Server { route } => {
            let dir = folder(root, &route)?;
            ensure!(
                dir.join("page.zidren").is_file() || dir.join("page.md").is_file(),
                "Create the page before attaching its server"
            );
            write(
                root,
                &dir.join("server.rs"),
                r#"use zidren_actions::{HttpContext, Data, Error, Form, Result, json};

pub fn load(_ctx: &HttpContext) -> Result<Data> {
    Ok(json!({"title": "New page"}))
}

pub fn action(_ctx: &mut HttpContext, _name: &str, _form: &Form) -> Result<()> {
    Err(Error::Forbidden)
}
"#,
            )
        }
        Make::Component { name } => {
            ensure!(
                identifier(&name) && name.as_bytes()[0].is_ascii_uppercase(),
                "Use a PascalCase component name"
            );
            write(
                root,
                &root.join("app/components").join(format!("{name}.zidren")),
                "<section>\n  <slot />\n</section>\n",
            )
        }
        Make::Migration { name, orm } => {
            ensure!(identifier(&name), "Use a name such as create_posts");
            let dir = root.join(if orm {
                "database/orm"
            } else {
                "database/migrations"
            });
            let mut number = 0_u32;
            let mut folders = vec![dir.clone()];
            if orm {
                folders.extend(
                    ["postgres", "mysql", "mariadb", "sqlite"].map(|driver| dir.join(driver)),
                );
            }
            for folder in folders.into_iter().filter(|dir| dir.is_dir()) {
                for entry in fs::read_dir(folder)? {
                    let filename = entry?.file_name();
                    if let Some((prefix, _)) = filename.to_string_lossy().split_once('_')
                        && let Ok(n) = prefix.parse::<u32>()
                    {
                        number = number.max(n);
                    }
                }
            }
            let next = number
                .checked_add(1)
                .context("Migration counter overflow")?;
            write(
                root,
                &dir.join(format!("{next:03}_{name}.sql")),
                &format!("-- {name}\n"),
            )
        }
    }
}
