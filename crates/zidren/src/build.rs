use super::*;
use std::fmt::Write;
use std::process::Command;
use zidren_compiler::codegen::emit;

const MANIFEST: &str = r#"
[workspace]
members = ["zidren-router","zidren-runtime","zidren-server"]
resolver = "3"

[workspace.package]
version = "0.1.0"
edition = "2024"

[workspace.dependencies]
zidren-router = { path = "zidren-router" }
zidren-runtime = { path = "zidren-runtime" }
axum = { version = "0.8", default-features = false, features = ["http1","tokio"] }
tokio = { version = "1", features = ["rt-multi-thread","macros","net"] }
percent-encoding = "2.3"
serde_json = "1"

[package]
name = "zidren-app"
version = "0.1.0"
edition = "2024"

[dependencies]
tokio.workspace = true
zidren-runtime.workspace = true
zidren-server = {path="zidren-server"}

[profile.release]
strip = true
"#;

fn write(path: &Path, data: impl AsRef<[u8]>) -> Result<()> {
    if fs::read(path).is_ok_and(|s| s == data.as_ref()) {
        return Ok(());
    }
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(path, data)?;
    Ok(())
}
pub fn build(root: &Path, site: &Site, port: u16) -> Result<PathBuf> {
    let dir = root.join(".zidren/build");
    write(&dir.join("Cargo.toml"), MANIFEST)?;
    if !dir.join("Cargo.lock").exists() {
        write(&dir.join("Cargo.lock"), include_str!("../../../Cargo.lock"))?;
    }
    // Bundle sources at CLI compile time. Installed binaries never reference
    // the original checkout or depend on unpublished packages on crates.io.
    macro_rules! bundle {
        ($name:literal) => {
            for (file, src) in [
                (
                    "Cargo.toml",
                    include_str!(concat!("../../", $name, "/Cargo.toml")),
                ),
                (
                    "src/lib.rs",
                    include_str!(concat!("../../", $name, "/src/lib.rs")),
                ),
            ] {
                write(&dir.join($name).join(file), src)?;
            }
        };
    }
    bundle!("zidren-server");
    bundle!("zidren-router");
    bundle!("zidren-runtime");
    write(
        &dir.join("zidren-runtime/src/client.rs"),
        include_str!("../../zidren-runtime/src/client.rs"),
    )?;
    let mut src = String::from(
        r#"use std::sync::{Arc,RwLock};
use zidren_server::{serve,Site};
#[allow(unused_imports)]
use zidren_runtime::{Op,Expr,Value};
#[tokio::main]
async fn main()->std::io::Result<()>{
let mut site=Site::default();
"#,
    );
    writeln!(
        src,
        "site.title={:?}.into(); site.styles={:?}.into();",
        site.title, site.styles
    )?;
    for (key, ops) in &site.templates {
        writeln!(src, "site.templates.insert({key:?}.into(),{});", emit(ops))?;
    }
    for route in &site.routes {
        writeln!(src, "site.routes.push({route:?}.into());")?
    }
    for (name, layouts) in &site.layouts {
        let names = layouts
            .iter()
            .map(|s| format!("{s:?}.into()"))
            .collect::<Vec<_>>()
            .join(",");
        writeln!(src, "site.layouts.insert({name:?}.into(),vec![{names}]);")?;
    }
    for (i, (path, (mime, content))) in site.assets.iter().enumerate() {
        let file = format!("asset-{i}");
        write(&dir.join("src").join(&file), content)?;
        writeln!(
            src,
            "site.assets.insert({path:?}.into(),({mime:?}.into(),include_bytes!({file:?}).to_vec()));"
        )?;
    }
    writeln!(src, "let default_port={port}u16;")?;
    src.push_str(
        r#"let port=std::env::var("PORT").map_or(default_port,|p|p.parse().expect("Invalid PORT"));
let host=std::env::var("HOST").unwrap_or_else(|_|"127.0.0.1".into());
serve(Arc::new(RwLock::new(Ok(Arc::new(site)))),&format!("{host}:{port}"),false).await
}
"#,
    );
    write(&dir.join("src/main.rs"), src)?;
    let result = Command::new("cargo")
        .current_dir(&dir)
        .args([
            "build",
            "--release",
            "--target-dir",
            "target",
            "--bin",
            "zidren-app",
        ])
        .status()?;
    ensure!(
        result.success(),
        "Cargo failed to build the production binary"
    );
    let name = format!("zidren-app{}", std::env::consts::EXE_SUFFIX);
    let output = root.join("dist").join(&name);
    fs::create_dir_all(root.join("dist"))?;
    fs::copy(dir.join("target/release").join(name), &output)?;
    Ok(output)
}
