use super::*;
use axum::{
    Router,
    http::{StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::get,
};
use std::io::{self, Write};
use walkdir::WalkDir;

fn ask(question: &str, default: &str) -> Result<String> {
    print!("{question} [{default}]: ");
    io::stdout().flush()?;
    let mut line = String::new();
    ensure!(io::stdin().read_line(&mut line)? > 0, "Input closed");
    Ok(if line.trim().is_empty() {
        default.to_owned()
    } else {
        line.trim().to_owned()
    })
}

pub fn create(path: Option<PathBuf>, mut template: Template, interactive: bool) -> Result<()> {
    if !interactive && let Some(path) = &path {
        return new(path, template);
    }
    let path = match path {
        Some(p) => p,
        None => PathBuf::from(ask("Project name", "my-app")?),
    };
    let default = match template {
        Template::Studio => "studio",
        _ => "minimal",
    };
    template = match ask(
        "Template (minimal or studio with accounts and SQLite)",
        default,
    )?
    .as_str()
    {
        "studio" => Template::Studio,
        "minimal" => Template::Minimal,
        _ => anyhow::bail!("Unknown template"),
    };
    let port = ask("Development port", "3000")?.parse::<u16>()?;
    let strategy = ask("Link prefetch (none, hover, viewport)", "none")?;
    ensure!(
        matches!(strategy.as_str(), "none" | "hover" | "viewport"),
        "Unknown prefetch strategy"
    );
    new(&path, template)?;
    let file = path.join("zidren.toml");
    let mut text = fs::read_to_string(&file)?.replace("port = 3000", &format!("port = {port}"));
    text.push_str(&format!(
        "\n[navigation_options]\nprefetch = {strategy:?}\n"
    ));
    fs::write(file, text)?;
    Ok(())
}

pub fn plugin(name: &str, args: &[String], optional: bool) -> Result<()> {
    let path = Path::new("zidren.toml");
    let doc = fs::read_to_string(path)?.parse::<toml_edit::DocumentMut>()?;
    let item = doc.get("plugins").and_then(|t| t.get(name));
    if optional && item.is_none() {
        return Ok(());
    }
    let Some(command) = item.and_then(|v| v.as_array()) else {
        anyhow::bail!("Configure plugins.{name} as an array of strings")
    };
    let argv: Vec<_> = command
        .iter()
        .map(|v| v.as_str().context("Expected string argument"))
        .collect::<Result<_>>()?;
    let (prog, flags) = argv.split_first().context("Empty plugin command")?;
    let status = Command::new(prog)
        .args(flags)
        .args(args)
        .env("ZIDREN_PLUGIN", name)
        .status()?;
    ensure!(status.success(), "Plugin {name} failed: {status}");
    Ok(())
}

pub fn analyze(dir: &Path) -> Result<()> {
    let mut report = Vec::new();
    for entry in WalkDir::new(dir) {
        let entry = entry?;
        if !entry.file_type().is_file() || entry.file_name() == ".zidren-static" {
            continue;
        }
        let path = entry.path();
        let size = entry.metadata()?.len();
        let inline = if path.extension().is_some_and(|s| s == "html") {
            let source = fs::read_to_string(path)?;
            let sum = |tag: &str| {
                source
                    .split(&format!("<{tag}"))
                    .skip(1)
                    .filter_map(|s| {
                        s.split_once('>')?
                            .1
                            .split_once(&format!("</{tag}>"))
                            .map(|v| v.0.len())
                    })
                    .sum::<usize>()
            };
            format!(
                "  inline styles {} B, scripts {} B",
                sum("style"),
                sum("script")
            )
        } else {
            String::new()
        };
        report.push((size, path.strip_prefix(dir)?.to_owned(), inline));
    }
    report.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for (size, path, inline) in &report {
        println!("{size:>10} B  {}{inline}", path.display());
    }
    println!(
        "{} files, {} bytes",
        report.len(),
        report.iter().map(|a| a.0).sum::<u64>()
    );
    Ok(())
}

fn file(base: &Path, path: &str) -> Option<Response> {
    let mut target = base.join(path.trim_start_matches('/'));
    if target.is_dir() {
        target.push("index.html")
    }
    let resolved = target.canonicalize().ok()?;
    if !resolved.starts_with(base) || !resolved.is_file() || resolved.ends_with(".zidren-static") {
        return None;
    }
    let mime = mime_guess::from_path(&resolved)
        .first_or_octet_stream()
        .to_string();
    Some(([("content-type", mime)], fs::read(resolved).ok()?).into_response())
}

pub async fn preview(dir: PathBuf, port: u16) -> Result<()> {
    let base = dir
        .canonicalize()
        .context("Run zidren build --static first")?;
    ensure!(
        base.join("index.html").is_file() || base.join(".zidren-static").is_file(),
        "Missing static site"
    );
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    println!(
        "Zidren preview listening on http://{}",
        listener.local_addr()?
    );
    let app = Router::new().fallback(get(move |uri: Uri| {
        let base = base.clone();
        async move {
            let Some(path) = zidren_router::decode(uri.path()) else {
                return StatusCode::BAD_REQUEST.into_response();
            };
            if path.contains(':') {
                return StatusCode::BAD_REQUEST.into_response();
            }
            tokio::task::spawn_blocking(move || {
                if !uri.path().ends_with('/')
                    && !uri.path().starts_with("//")
                    && base.join(path.trim_start_matches('/')).is_dir()
                {
                    let mut location = format!("{}/", uri.path());
                    if let Some(query) = uri.query() {
                        location.push('?');
                        location.push_str(query);
                    }
                    return axum::response::Redirect::permanent(&location).into_response();
                }
                file(&base, &path).unwrap_or_else(|| {
                    let mut r =
                        file(&base, "404.html").unwrap_or_else(|| "Not found".into_response());
                    *r.status_mut() = StatusCode::NOT_FOUND;
                    r
                })
            })
            .await
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
        }
    }));
    axum::serve(listener, app).await?;
    Ok(())
}
