use anyhow::{Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, SystemTime},
};
use walkdir::WalkDir;

fn inputs(root: &Path, retry: bool) -> Vec<(PathBuf, SystemTime, u64)> {
    snapshot(root, retry, false)
}

fn snapshot(root: &Path, templates: bool, tests: bool) -> Vec<(PathBuf, SystemTime, u64)> {
    let mut files = vec![];
    for folder in ["app", "database", "zidren.toml", "tests", "public"] {
        if !tests && matches!(folder, "tests" | "public") {
            continue;
        }
        for entry in WalkDir::new(root.join(folder))
            .sort_by_file_name()
            .into_iter()
            .flatten()
        {
            let p = entry.path();
            if entry.file_type().is_file()
                && !p.components().any(|part| part.as_os_str() == "__pycache__")
                && (tests
                    || p.ends_with("zidren.toml")
                    || matches!(p.extension().and_then(|v| v.to_str()), Some("rs" | "sql"))
                    || templates
                        && (p.ends_with("page.md") || p.extension().is_some_and(|s| s == "zidren")))
                && let Ok(m) = entry.metadata()
            {
                files.push((
                    p.to_owned(),
                    m.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                    m.len(),
                ));
            }
        }
    }
    files
}

pub fn watch_tests(root: &Path, filter: Option<&str>, browser: bool) -> Result<()> {
    zidren::config(root)?;
    let snapshot = || snapshot(root, true, true);
    loop {
        let before = snapshot();
        let run = if browser {
            zidren::browser_test
        } else {
            zidren::test
        };
        if let Err(error) = run(root, filter, false) {
            eprintln!("{error:#}");
        }
        eprintln!("Watching for changes. Press Ctrl+C to stop.");
        while snapshot() == before {
            thread::sleep(Duration::from_millis(350));
        }
    }
}

struct Server {
    child: Child,
    copy: Option<PathBuf>,
}
impl Drop for Server {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        for _ in 0..100 {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(path) = &self.copy {
            let _ = fs::remove_file(path);
        }
    }
}

pub fn supervise(root: &Path, host: &str, port: u16) -> Result<()> {
    let dir = root
        .join(".zidren")
        .join(format!("run-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let error = dir.join("error.txt");
    fs::write(&error, "")?;
    let port = if port == 0 {
        std::net::TcpListener::bind((host, 0))?.local_addr()?.port()
    } else {
        port
    };
    let mut server: Option<Server> = None;
    let mut retry = false;
    for revision in 0u64.. {
        let mut before = inputs(root, retry);
        let native = zidren::has_backend(root)?;
        let build = if native {
            zidren::backend(root, zidren::Mode::Reload)
        } else {
            Ok(std::env::current_exe()?)
        };
        let failed = build.is_err();
        match build {
            Ok(path) => {
                // Keep Cargo's executable unlocked on Windows.
                let copy = dir.join(format!("app-{revision}{}", std::env::consts::EXE_SUFFIX));
                let mut cmd = if native {
                    fs::copy(path, &copy)?;
                    Command::new(&copy)
                } else {
                    let mut cmd = Command::new(path);
                    cmd.args(["dev", "--host", host, "--port", &port.to_string()]);
                    cmd
                };
                drop(server.take());
                fs::write(&error, "")?;
                let child = cmd
                    .env("HOST", host)
                    .env("PORT", port.to_string())
                    .env("ZIDREN_DEV_CHILD", &error)
                    .stdin(Stdio::piped())
                    .spawn()?;
                server = Some(Server {
                    child,
                    copy: native.then_some(copy),
                });
            }
            Err(e) => {
                eprintln!("{e:#}");
                fs::write(&error, format!("{e:#}"))?;
            }
        }
        if retry != failed {
            if inputs(root, retry) != before {
                continue;
            }
            retry = failed;
            before = inputs(root, retry);
        }
        loop {
            if let Some(s) = &mut server
                && let Some(status) = s.child.try_wait()?
            {
                ensure!(status.success(), "Server stopped: {status}");
                return Ok(());
            }
            thread::sleep(Duration::from_millis(350));
            if before != inputs(root, retry) {
                break;
            }
        }
        eprintln!("Reloading Zidren backend...");
    }
    Ok(())
}
