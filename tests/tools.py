"""Check CLI creation, plugins, analysis and static HTTP preview."""
from pathlib import Path
import os
import tempfile
import subprocess
from smoke import read, serve

with tempfile.TemporaryDirectory() as tmp:
    app = Path(tmp)/"demo"
    subprocess.run(["zidren","new"],input="demo\nminimal\n3456\nhover\n",text=True,cwd=tmp,check=True)
    assert '3456' in (app/"zidren.toml").read_text()
    with (app/"zidren.toml").open("a") as f:
        f.write('\n[plugins]\nbefore_build=["python","plugin.py"]\nprobe=["python","plugin.py"]\n')
    (app/".env").write_text('Z_TEST_BASE="base value"\nZ_TEST_OVERRIDE=base\nZ_TEST_HOST=file')
    (app/".env.development").write_text("Z_TEST_PROFILE=dev\nZ_TEST_OVERRIDE=dev")
    (app/".env.production").write_text("Z_TEST_PROFILE=prod\nZ_TEST_OVERRIDE=prod")
    (app/".env.local").write_text("Z_TEST_OVERRIDE=local\nZ_TEST_HOST=local")
    (app/"plugin.py").write_text("""from pathlib import Path
from os import environ
assert environ["Z_TEST_BASE"] == "base value"
assert environ["Z_TEST_OVERRIDE"] == "local"
assert environ["Z_TEST_HOST"] == "host"
assert environ["Z_TEST_PROFILE"] == ("prod" if environ["ZIDREN_PLUGIN"] == "before_build" else "dev")
Path("public/marker.txt").write_text("ok")
""")
    env = dict(os.environ, Z_TEST_HOST="host")
    subprocess.run(["zidren","plugin","probe"],cwd=app,check=True,env=env)
    subprocess.run(["zidren","build","--static"],cwd=app,check=True,env=env)
    assert not list((app/"dist/static").rglob(".env*"))
    for topic in ["start", "components", "routing", "cli"]:
        assert (app/"dist/static/guide"/topic/"index.html").is_file()
    (app/".env.local").write_text("BAD='private-unclosed")
    bad = subprocess.run(["zidren","check"],cwd=app,capture_output=True)
    assert bad.returncode and b".env.local" in bad.stderr and b"private-unclosed" not in bad.stderr
    assert b"index.html" in subprocess.check_output(["zidren","analyze"],cwd=app)
    with serve(["zidren","preview","--port","0"],app) as port:
        assert read(port,"/marker.txt")==b"ok"
        assert b'data-prefetch="hover"' in read(port,"/pricing/")
        read(port,"/pricing?q=1",308)
        read(port,"/missing",404)
        read(port,"/../zidren.toml",400)
