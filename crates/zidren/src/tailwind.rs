use anyhow::{Context, Result, bail, ensure};
use cssparser::{Parser, ParserInput, Token};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const VERSION: &str = "v4.3.5";

pub(super) fn enabled(css: &str) -> bool {
    let mut input = ParserInput::new(css.trim_start_matches('\u{feff}'));
    let mut parser = Parser::new(&mut input);
    while let Ok(token) = parser.next() {
        if matches!(token, Token::AtKeyword(name) if name.eq_ignore_ascii_case("import"))
            && let Ok(path) = parser.expect_url_or_string()
            && (path == "tailwindcss" || path.starts_with("tailwindcss/"))
        {
            return true;
        }
    }
    false
}

fn asset() -> Result<(&'static str, &'static str)> {
    use env::consts::{ARCH, OS};
    Ok(match (OS, ARCH, cfg!(target_env = "musl")) {
        ("windows", "x86_64", _) => (
            "tailwindcss-windows-x64.exe",
            "2803583268c53f4713e89943e211081fddb186c0a4a7d07b5c342c6ae853ec95",
        ),
        ("macos", "x86_64", _) => (
            "tailwindcss-macos-x64",
            "a63702686a3ed048b3135d84a73be49ea9d47f880c9b20e54b3ef60934ad8cdf",
        ),
        ("macos", "aarch64", _) => (
            "tailwindcss-macos-arm64",
            "f3f4f5d1727e2b693b8f1c9a1492b5dd87008c86ea286bee1589cb458e6235fc",
        ),
        ("linux", "x86_64", true) => (
            "tailwindcss-linux-x64-musl",
            "bb050edd13f15006d872a9bb1772b908618a8df6806d30bf095cba26a09e640b",
        ),
        ("linux", "aarch64", true) => (
            "tailwindcss-linux-arm64-musl",
            "564dad3028c029b0c69042c66a7a79873ed7289b73fcb7b37973fbf79cb9a32f",
        ),
        ("linux", "x86_64", false) => (
            "tailwindcss-linux-x64",
            "e47695cee3f0d90623a91f3939b08bdee610eb5ad99340adff9d4145b284d6cc",
        ),
        ("linux", "aarch64", false) => (
            "tailwindcss-linux-arm64",
            "ffcd0d21dbd7c605dc12743ff0c0b47debc963c86b399674084c1c8f2c96ecad",
        ),
        _ => bail!("No standalone Tailwind CSS {VERSION} for {OS}/{ARCH}"),
    })
}

fn verify(path: &Path, expected: &str) -> Result<()> {
    let mut hash = Sha256::new();
    std::io::copy(&mut fs::File::open(path)?, &mut hash)?;
    ensure!(
        format!("{:x}", hash.finalize()) == expected,
        "Tailwind CSS SHA-256 mismatch at {}. Remove the file and retry.",
        path.display()
    );
    Ok(())
}

fn compiler() -> Result<PathBuf> {
    let (name, digest) = asset()?;
    let cache = if cfg!(windows) {
        env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| env::home_dir().map(|home| home.join(".cache")))
    }
    .filter(|p| p.is_absolute())
    .context("Expected an absolute user cache directory")?;
    let dir = cache.join("zidren/tailwindcss").join(VERSION);
    let path = dir.join(name);
    if !path.try_exists()? {
        fs::create_dir_all(&dir)?;
        let tmp = tempfile::NamedTempFile::new_in(&dir)?;
        let url = format!(
            "https://github.com/tailwindlabs/tailwindcss/releases/download/{VERSION}/{name}"
        );
        eprintln!("Downloading Tailwind CSS {VERSION} to {}", path.display());
        let status = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" })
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
                "300",
                &url,
            ])
            .stdout(tmp.reopen()?)
            .status()
            .context("Run curl to download Tailwind CSS")?;
        ensure!(status.success(), "Cannot download {url}");
        verify(tmp.path(), digest)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o700))?;
        }
        // Another build may have populated the cache during the download.
        match tmp.persist_noclobber(&path) {
            Ok(_) => return Ok(path),
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => (),
            Err(e) => return Err(e.into()),
        }
    }
    verify(&path, digest)?;
    Ok(path)
}

pub(super) fn compile(app: &Path) -> Result<String> {
    let output = Command::new(compiler()?)
        .current_dir(app)
        .args(["-i", "global.css", "--silent"])
        .output()
        .context("Run standalone Tailwind CSS")?;
    ensure!(
        output.status.success(),
        "Tailwind CSS {VERSION} failed ({}): {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8(output.stdout)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_tailwind_imports_enable_the_compiler() {
        assert!(enabled(r#"@import "tailwindcss";"#));
        assert!(enabled(
            "@charset 'utf-8'; @import /* theme */ 'tailwindcss/theme.css' layer(theme);"
        ));
        assert!(!enabled(
            "/* @import 'tailwindcss'; */ @import 'tailwindcss-extra'; a { content: \"@import 'tailwindcss';\" }"
        ));
    }
}
