use anyhow::{Context, Result, ensure};
use clap::Args;
use semver::Version;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};
use toml_edit::{DocumentMut, value};

#[derive(Args)]
pub struct Options {
    /// Validate and report pending migrations. Exit nonzero if changes are needed.
    #[arg(long, conflicts_with_all=["dry_run","rollback"])]
    check: bool,
    /// Preview changes without writing to the project.
    #[arg(long, conflicts_with = "rollback")]
    dry_run: bool,
    /// Restore the previous project configuration unless it has since changed.
    #[arg(long, conflicts_with_all=["from","version","cli"])]
    rollback: bool,
    /// Original version of a project created before version tracking.
    #[arg(long, conflicts_with = "cli")]
    from: Option<Version>,
    /// Require this exact target version.
    #[arg(long)]
    version: Option<Version>,
    /// Update the CLI from GitHub Releases or an optional trusted repository checkout.
    #[arg(long, num_args = 0..=1, value_name = "CHECKOUT")]
    cli: Option<Option<PathBuf>>,
}

fn replace(path: &Path, content: &str) -> Result<()> {
    let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    if let Ok(meta) = path.metadata() {
        file.as_file().set_permissions(meta.permissions())?;
    }
    file.write_all(content.as_bytes())?;
    file.as_file().sync_all()?;
    file.persist(path)?;
    Ok(())
}

// Windows denies replacement of a running image. Keep the running image
// as a backup and replace an unlocked copy at the installed path.
#[cfg(windows)]
fn prepare_self_update() -> Result<()> {
    use std::env;
    let exe = env::current_exe()?.canonicalize()?;
    let root = install_root()?;
    if root.join("bin/zidren.exe").canonicalize().ok().as_ref() != Some(&exe) {
        return Ok(());
    }
    let backup = exe.with_extension("exe.previous");
    ensure!(
        !backup.is_symlink(),
        "Refusing to overwrite a symlinked backup"
    );
    let mut copy = tempfile::NamedTempFile::new_in(exe.parent().unwrap())?;
    std::io::copy(&mut fs::File::open(&exe)?, &mut copy)?;
    copy.as_file().sync_all()?;
    fs::rename(&exe, &backup).context("Cannot back up the running CLI")?;
    if let Err(error) = copy.persist_noclobber(&exe) {
        fs::rename(&backup, &exe)
            .with_context(|| format!("Restore the CLI from {}", backup.display()))?;
        return Err(error.into());
    }
    Ok(())
}

fn download(url: &str) -> Result<Vec<u8>> {
    let output = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" })
        .args([
            "-q",
            "-fsSL",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--retry",
            "2",
            "--max-time",
            "120",
            url,
        ])
        .output()
        .context("Run curl to download the Zidren release")?;
    ensure!(
        output.status.success(),
        "Cannot download {url}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(output.stdout)
}

fn release_version() -> Result<Version> {
    let data = download("https://api.github.com/repos/zidren-lab/zidren/releases/latest")?;
    let release: serde_json::Value = serde_json::from_slice(&data)?;
    let tag = release["tag_name"]
        .as_str()
        .and_then(|tag| tag.strip_prefix('v'))
        .context("Missing version in GitHub release")?;
    Ok(Version::parse(tag)?)
}

fn install_root() -> Result<PathBuf> {
    std::env::var_os("CARGO_INSTALL_ROOT")
        .or_else(|| std::env::var_os("CARGO_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|home| home.join(".cargo")))
        .context("Cannot locate the Zidren installation directory")
}

fn install_release(
    version: &Version,
    root: &Path,
    fetch: impl Fn(&str) -> Result<Vec<u8>>,
) -> Result<()> {
    use sha2::{Digest, Sha256};
    let target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-musl",
        ("linux", "aarch64") => "aarch64-unknown-linux-musl",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        ("windows", "x86_64") => "x86_64-pc-windows-msvc.exe",
        _ => anyhow::bail!("No Zidren release binary for this platform"),
    };
    let asset = format!("zidren-{target}");
    let url = format!("https://github.com/zidren-lab/zidren/releases/download/v{version}/{asset}");
    let checksum = String::from_utf8(fetch(&format!("{url}.sha256"))?)?;
    let binary = fetch(&url)?;
    ensure!(
        !binary.is_empty() && checksum.trim() == format!("{:x}  {asset}", Sha256::digest(&binary)),
        "Zidren checksum mismatch"
    );
    let bin = root.join("bin");
    fs::create_dir_all(&bin)?;
    let dest = bin.join(format!("zidren{}", std::env::consts::EXE_SUFFIX));
    let mut staged = tempfile::NamedTempFile::new_in(&bin)?;
    staged.write_all(&binary)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        staged
            .as_file()
            .set_permissions(fs::Permissions::from_mode(0o755))?;
    }
    staged.as_file().sync_all()?;
    #[cfg(windows)]
    prepare_self_update()?;
    staged.persist(dest)?;
    Ok(())
}

fn update_cli(installed: &Version, checkout: Option<&Path>, options: &Options) -> Result<()> {
    let mut cargo = Command::new("cargo");
    cargo.args(["install", "--locked", "--force"]);
    let target = if let Some(checkout) = checkout {
        let manifest = fs::read_to_string(checkout.join("Cargo.toml"))
            .context("Expected a Zidren workspace")?
            .parse::<DocumentMut>()?;
        let source = manifest
            .get("workspace")
            .and_then(|w| w.get("package"))
            .and_then(|p| p.get("version"))
            .and_then(|v| v.as_str())
            .context("Missing workspace.package.version")?;
        let target = Version::parse(source)?;
        let path = checkout.join("crates/zidren-cli");
        ensure!(
            path.join("Cargo.toml").is_file() && checkout.join("Cargo.lock").is_file(),
            "Expected a locked Zidren checkout"
        );
        cargo.arg("--path").arg(&path);
        println!("Source checkout at {}", path.display());
        target
    } else {
        match &options.version {
            Some(version) => version.clone(),
            None => release_version()?,
        }
    };
    ensure!(
        &target >= installed,
        "Refusing to downgrade the CLI from {installed} to {target}"
    );
    ensure!(
        options.version.as_ref().is_none_or(|v| v == &target),
        "Source contains CLI {target}"
    );
    println!("Running CLI {installed}. Available CLI {target}.");
    if options.check {
        ensure!(&target == installed, "CLI upgrade available");
        return Ok(());
    }
    if checkout.is_none() && &target == installed {
        println!("CLI is up to date.");
        return Ok(());
    }
    if options.dry_run {
        if checkout.is_some() {
            println!("Would rebuild and install CLI {target} with Cargo");
        } else {
            println!("Would download and verify CLI {target} from GitHub Releases");
        }
        return Ok(());
    }
    if checkout.is_some() {
        #[cfg(windows)]
        prepare_self_update()?;
        ensure!(cargo.status()?.success(), "CLI installation failed");
    } else {
        install_release(&target, &install_root()?, download)?;
    }
    println!("Installed CLI {target}. Run zidren upgrade in each application.");
    Ok(())
}

pub fn run(root: &Path, options: Options) -> Result<()> {
    let installed = Version::parse(env!("CARGO_PKG_VERSION"))?;
    if let Some(checkout) = &options.cli {
        return update_cli(&installed, checkout.as_deref(), &options);
    }

    let path = root.join("zidren.toml");
    let original = fs::read_to_string(&path)
        .context("Run zidren upgrade in a project containing zidren.toml")?;
    ensure!(
        !path.is_symlink(),
        "Refusing to replace a symlinked zidren.toml"
    );
    let backup = root.join(".zidren/upgrade.toml");
    if options.rollback {
        let saved = fs::read_to_string(&backup)
            .context("No previous project upgrade to restore")?
            .parse::<DocumentMut>()?;
        let before = saved
            .get("before")
            .and_then(|v| v.as_str())
            .context("Invalid backup")?;
        ensure!(
            saved.get("after").and_then(|v| v.as_str()) == Some(&original),
            "zidren.toml has changed since upgrade. Keep your edits or restore manually from {}",
            backup.display()
        );
        before.parse::<DocumentMut>()?;
        replace(&path, before)?;
        println!("Restored the previous zidren.toml");
        return Ok(());
    }
    ensure!(
        options.version.as_ref().is_none_or(|v| v == &installed),
        "This CLI targets {installed}. Install the requested CLI first."
    );
    let mut doc = original.parse::<DocumentMut>()?;
    let recorded = doc
        .get("zidren_version")
        .map(|v| {
            Version::parse(
                v.as_str()
                    .context("zidren_version must be a version string")?,
            )
            .context("Invalid zidren_version")
        })
        .transpose()?;
    if let (Some(a), Some(b)) = (&recorded, &options.from) {
        ensure!(a == b, "--from conflicts with zidren_version {a}");
    }
    if let Some(current) = recorded.as_ref().or(options.from.as_ref()) {
        println!("Project {current}. CLI {installed}.");
        ensure!(
            current <= &installed,
            "Project requires a newer CLI. Refusing to downgrade."
        );
        ensure!(
            current >= &Version::new(0, 2, 0),
            "No migration available before 0.2.0"
        );
        if current < &Version::new(0, 3, 0) && !doc.contains_key("navigation") {
            doc["navigation"] = value(false);
            println!("Preserve 0.2 navigation with navigation = false");
        }
    } else {
        println!(
            "Unversioned project. Keeping current defaults. For 0.2 projects use --from 0.2.0."
        );
    }
    let pending = recorded.as_ref() != Some(&installed);
    if pending {
        let mut item = value(installed.to_string());
        if let Some(old) = doc.get("zidren_version").and_then(|v| v.as_value()) {
            *item.as_value_mut().unwrap().decor_mut() = old.decor().clone();
        }
        doc["zidren_version"] = item;
        println!("Set zidren_version = \"{installed}\"");
    }
    let mut next = if pending {
        doc.to_string()
    } else {
        original.clone()
    };
    if original.contains("\r\n") {
        next = next.replace("\r\n", "\n").replace('\n', "\r\n");
    }
    // Validate the proposed configuration and handlers away from live build caches.
    let scratch = tempfile::tempdir()?;
    for folder in ["app", "database", "public"] {
        let base = root.join(folder);
        if !base.exists() {
            continue;
        }
        for entry in walkdir::WalkDir::new(&base).follow_root_links(false) {
            let entry = entry?;
            let dest = scratch.path().join(entry.path().strip_prefix(root)?);
            if entry.file_type().is_dir() {
                fs::create_dir_all(dest)?;
            } else if entry.file_type().is_file() {
                fs::copy(entry.path(), dest)?;
            }
        }
    }
    fs::write(scratch.path().join("zidren.toml"), &next)?;
    let site = zidren::load(scratch.path())?;
    if zidren::has_backend(scratch.path())? {
        zidren::backend(scratch.path(), zidren::Mode::Check)?;
        if zidren::uses_database(scratch.path(), &site)? {
            println!("Run the new release binary with migrate before serving.");
        }
    }
    if !pending {
        println!("Project validated and current at {installed}.");
        return Ok(());
    }
    ensure!(!options.check, "Migration pending. Run zidren upgrade");
    if options.dry_run {
        println!("Validated. No project files changed.");
        return Ok(());
    }
    ensure!(
        fs::read_to_string(&path)? == original,
        "Configuration changed during validation. Retry."
    );
    let mut saved = DocumentMut::new();
    saved["before"] = value(original);
    saved["after"] = value(next.clone());
    fs::create_dir_all(root.join(".zidren"))?;
    replace(&backup, &saved.to_string())?;
    replace(&path, &next)?;
    println!(
        "Upgraded to {installed}. Use zidren upgrade --rollback to undo the configuration change."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    #[test]
    fn release_installs_only_verified_bytes() -> Result<()> {
        let root = tempfile::tempdir()?;
        let version = Version::new(1, 2, 3);
        let install = |payload: &[u8]| {
            install_release(&version, root.path(), |url| {
                assert!(url.starts_with(
                    "https://github.com/zidren-lab/zidren/releases/download/v1.2.3/zidren-"
                ));
                if let Some(path) = url.strip_suffix(".sha256") {
                    let name = path.rsplit('/').next().unwrap();
                    Ok(format!("{:x}  {name}\n", Sha256::digest(b"verified")).into_bytes())
                } else {
                    Ok(payload.to_vec())
                }
            })
        };
        install(b"verified")?;
        assert!(install(b"corrupted").is_err());
        let installed = root
            .path()
            .join("bin")
            .join(format!("zidren{}", std::env::consts::EXE_SUFFIX));
        assert_eq!(fs::read(installed)?, b"verified");
        Ok(())
    }
}
