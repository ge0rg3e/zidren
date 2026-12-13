mod build;
use anyhow::{Context, Result, bail, ensure};
pub use build::build;
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;
use zidren_compiler::{Signatures, compile, signature};
pub use zidren_runtime as runtime;
pub use zidren_server::{LiveSite, Site, serve};

#[derive(Deserialize)]
pub struct Config {
    pub name: String,
    #[serde(default = "default_port")]
    pub port: u16,
}
fn default_port() -> u16 {
    3000
}
pub fn config(root: &Path) -> Result<Config> {
    let s = fs::read_to_string(root.join("zidren.toml"))
        .context("Missing zidren.toml. Run this command in a Zidren project.")?;
    toml::from_str(&s).context("Invalid zidren.toml")
}

fn files(root: &Path) -> Result<Vec<PathBuf>> {
    if !root.exists() {
        return Ok(vec![]);
    }
    let mut list = vec![];
    for entry in WalkDir::new(root)
        .follow_root_links(false)
        .sort_by_file_name()
    {
        let entry = entry?;
        if entry.file_type().is_file() {
            list.push(entry.into_path())
        }
    }
    Ok(list)
}
fn relative(base: &Path, path: &Path) -> Result<String> {
    Ok(path
        .strip_prefix(base)?
        .to_str()
        .context("Expected UTF-8 filenames")?
        .replace('\\', "/"))
}

fn validate_pattern(route: &str) -> Result<()> {
    let mut seen = BTreeSet::new();
    for segment in route.split('/') {
        if let Some(name) = segment.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            ensure!(
                !name.is_empty()
                    && !name.as_bytes()[0].is_ascii_digit()
                    && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                    && seen.insert(name),
                "Invalid or repeated parameter in {route}"
            );
        } else {
            ensure!(
                !segment.contains(['[', ']', '?', '#']),
                "Invalid route {route}"
            )
        }
    }
    Ok(())
}

pub fn load(root: &Path) -> Result<Site> {
    let mut site = Site {
        title: config(root)?.name,
        ..Site::default()
    };
    let mut signatures = Signatures::new();
    let mut sources = BTreeMap::new();
    let mut graph = BTreeMap::new();
    let routes = root.join("app/routes");
    let components = root.join("app/components");
    for path in files(&components)? {
        if path.extension().is_none_or(|v| v != "zidren") {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|v| v.to_str())
            .context("Invalid component name")?;
        ensure!(
            name.starts_with(|c: char| c.is_ascii_uppercase())
                && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'),
            "Component filenames must be PascalCase: {name}"
        );
        let file = relative(root, &path)?;
        let src = fs::read_to_string(&path)?;
        ensure!(
            signatures
                .insert(name.to_string(), signature(&file, &src)?)
                .is_none(),
            "Duplicate component {name}"
        );
        sources.insert(name.to_owned(), (file, src));
    }
    for path in files(&routes)? {
        if path.extension().is_none_or(|v| v != "zidren") {
            continue;
        }
        let filename = relative(&routes, &path)?;
        let dir = filename.rsplit_once('/').map_or("", |(dir, _)| dir);
        let key = match filename.rsplit('/').next().unwrap() {
            "page.zidren" => {
                let route = format!("/{dir}");
                validate_pattern(&route)?;
                site.routes.push(route.clone());
                route
            }
            "layout.zidren" => format!("@{dir}"),
            "404.zidren" | "500.zidren" if dir.is_empty() => filename[..3].to_owned(),
            _ => bail!("Unknown route file: {filename}"),
        };
        let file = relative(root, &path)?;
        let source = fs::read_to_string(path)?;
        ensure!(
            signature(&file, &source)?.is_empty(),
            "{file}: route files cannot require props"
        );
        sources.insert(key, (file, source));
    }
    ensure!(
        !site.routes.is_empty(),
        "Add app/routes/page.zidren to create your first route"
    );
    site.routes
        .sort_by(|a, b| zidren_router::priority(a).cmp(&zidren_router::priority(b)));
    for pair in site.routes.windows(2) {
        ensure!(
            zidren_router::priority(&pair[0]) != zidren_router::priority(&pair[1]),
            "Conflicting routes {} and {}",
            pair[0],
            pair[1]
        )
    }
    for (name, (file, source)) in sources {
        let unit = compile(&file, &source, &signatures)?;
        graph.insert(name.clone(), unit.refs);
        site.styles.push_str(&unit.css);
        site.templates.insert(name, unit.ops);
    }
    let mut done = BTreeSet::new();
    for name in graph.keys() {
        check_cycles(name, &graph, &mut vec![], &mut done)?
    }
    for path in site.routes.iter().chain(
        site.templates
            .keys()
            .filter(|k| matches!(k.as_str(), "404" | "500")),
    ) {
        let mut dir = path.strip_prefix('/').unwrap_or("");
        let mut layouts = vec![];
        loop {
            let key = format!("@{dir}");
            if site.templates.contains_key(&key) {
                layouts.push(key)
            }
            if dir.is_empty() {
                break;
            }
            dir = dir.rsplit_once('/').map_or("", |(parent, _)| parent);
        }
        site.layouts.insert(path.clone(), layouts);
    }
    let public = root.join("public");
    for path in files(&public)? {
        let url = format!("/{}", relative(&public, &path)?);
        ensure!(
            !site.routes.contains(&url),
            "Public file conflicts with route {url}"
        );
        let mime = mime_guess::from_path(&path)
            .first_or_octet_stream()
            .to_string();
        site.assets.insert(url, (mime, fs::read(&path)?));
    }
    Ok(site)
}
fn check_cycles<'a>(
    name: &'a str,
    graph: &'a BTreeMap<String, BTreeSet<String>>,
    stack: &mut Vec<&'a str>,
    done: &mut BTreeSet<&'a str>,
) -> Result<()> {
    if done.contains(name) {
        return Ok(());
    }
    ensure!(
        !stack.contains(&name),
        "Circular component: {} -> {name}",
        stack.join(" -> ")
    );
    stack.push(name);
    for child in &graph[name] {
        check_cycles(child, graph, stack, done)?
    }
    stack.pop();
    done.insert(name);
    Ok(())
}
