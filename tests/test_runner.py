"""Run with the current CLI on PATH. Pass a disposable starter project to reuse its Cargo cache."""
from pathlib import Path
import subprocess
import sys
import tempfile
import time


def check(root):
    def run(*args, expected=True):
        result = subprocess.run(["zidren", *args], cwd=root, stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT, text=True, timeout=600)
        assert (result.returncode == 0) == expected, result.stdout
        return result.stdout

    assert "home_loads" in run("test", "--list")
    path = root / "tests/isolated.rs"
    assert not path.exists(), path
    run("make", "test", "isolated")
    try:
        path.write_text('''use crate::TestApp;

#[test]
fn isolated_clients() {
    let mut first = TestApp::new();
    let mut second = TestApp::new();
    assert_ne!(first.root(), second.root());
    let saved = first.root().to_owned();
    first.get("/missing").assert_status(404);
    drop(first);
    assert!(!saved.exists());
    second.get("/").assert_status(200).assert_contains("Hello, Zidren");
}
''')
        output = run("test", "isolated_clients")
        assert "1 passed" in output and "1 filtered out" in output, output
        good = path.read_text()
        path.write_text(good.replace("assert_status(404)", "assert_status(200)"))
        assert "GET /missing returned 404" in run("test", expected=False)
        with tempfile.TemporaryDirectory() as logs:
            log = Path(logs) / "watch.log"
            with log.open("wb") as stream:
                proc = subprocess.Popen(["zidren", "test", "--watch", "isolated_clients"],
                                        cwd=root, stdout=stream, stderr=subprocess.STDOUT)
                try:
                    for expected in ["FAILED", "1 passed"]:
                        deadline = time.monotonic() + 120
                        while True:
                            result = log.read_text(errors="replace")
                            if expected in result and result.rstrip().endswith("Ctrl+C to stop."):
                                break
                            assert proc.poll() is None and time.monotonic() < deadline, result
                            time.sleep(.2)
                        if expected == "FAILED":
                            path.write_text(good)
                finally:
                    proc.terminate()
                    proc.wait(timeout=10)
    finally:
        path.unlink()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        if len(sys.argv) > 1:
            root = Path(sys.argv[1]).resolve()
        else:
            root = Path(tmp) / "demo"
            subprocess.run(["zidren", "new", root], check=True)
        check(root)
    print("Test discovery, isolation, filtering, failure status and watch recovery passed.")
