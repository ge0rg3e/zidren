"""Build self-contained Cargo packages in a disposable workspace (Python 3.11+)."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def copy(source, dest):
    dest.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, dest)


def stage(dest):
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text())
    version = manifest["workspace"]["package"]["version"]
    paths = subprocess.check_output(
        ["git", "ls-files", "-z", "Cargo.toml", "Cargo.lock", "crates",
         "templates/minimal", "examples/studio", "examples/playground/app/components",
         "examples/mail/app/emails/welcome.zidren"], cwd=ROOT
    ).decode().split("\0")
    cli = dest / "crates/zidren-cli"
    core = dest / "crates/zidren"
    for item in filter(None, paths):
        path = Path(item)
        if path.parts[0] in ("templates", "examples"):
            copy(ROOT / path, cli / "embedded" / path)
        else:
            copy(ROOT / path, dest / path)
    copy(ROOT / "Cargo.lock", core / "embedded/workspace.lock")
    # Keep registry links usable outside the repository.
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    repo = manifest["workspace"]["package"]["repository"]
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    for prefix in ("docs", "extensions", "examples", "editors"):
        readme = readme.replace(f"]({prefix}/", f"]({repo}/blob/{revision}/{prefix}/")
    (cli / "README.md").write_text(readme, encoding="utf-8")
    for folder in (dest / "crates").iterdir():
        copy(ROOT / "LICENSE", folder / "LICENSE")
        package = tomllib.loads((folder / "Cargo.toml").read_text())
        if package["package"]["version"] != {"workspace": True}:
            raise ValueError(f"{folder.name} must inherit the workspace version")
        if folder.name in ("zidren-runtime", "zidren-router", "zidren-server",
                           "zidren-compiler", "zidren-actions"):
            # A nested Cargo.toml would cause Cargo to skip the entire directory.
            embedded = core / "embedded" / folder.name
            copy(folder / "Cargo.toml", embedded / "Cargo.toml.in")
            shutil.copytree(folder / "src", embedded / "src")
    # Only redirect compile-time includes in the staged sources.
    for folder, files in [(cli, ("main.rs", "make.rs")), (core, ("build.rs", "optimize.rs"))]:
        for name in files:
            path = folder / "src" / name
            lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
            for i, line in enumerate(lines):
                if "include_str!(" in line:
                    lines[i] = (line.replace("../../../Cargo.lock", "../embedded/workspace.lock")
                                .replace('"../../../', '"../embedded/')
                                .replace('"../../', '"../embedded/')
                                .replace('"/Cargo.toml"', '"/Cargo.toml.in"'))
            path.write_text("".join(lines), encoding="utf-8")
    return version


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--publish", action="store_true")
    source = parser.add_mutually_exclusive_group()
    source.add_argument("--tag")
    source.add_argument("--workspace-version", action="store_true",
                        help="Publish the checked-out branch at its Cargo.toml version")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        workspace = Path(tmp)
        version = stage(workspace)
        if args.tag and args.tag != f"v{version}":
            parser.error(f"Expected tag v{version}")
        if args.publish and not (args.tag or args.workspace_version):
            parser.error("Choose --tag or --workspace-version when publishing")
        env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target/release-check"))
        subprocess.run(["cargo", "publish" if args.publish else "package",
                        "--workspace", "--locked"], cwd=workspace, env=env, check=True)


if __name__ == "__main__":
    main()
