"""Check CLI creation, plugins, analysis and static HTTP preview."""
from pathlib import Path
import tempfile
import subprocess
from smoke import read, serve

with tempfile.TemporaryDirectory() as tmp:
    app = Path(tmp)/"demo"
    subprocess.run(["zidren","new"],input="demo\nminimal\n3456\nhover\n",text=True,cwd=tmp,check=True)
    assert '3456' in (app/"zidren.toml").read_text()
    with (app/"zidren.toml").open("a") as f:
        f.write('\n[plugins]\nbefore_build=["python","plugin.py"]\n')
    (app/"plugin.py").write_text('from pathlib import Path\nPath("public/marker.txt").write_text("ok")')
    subprocess.run(["zidren","build","--static"],cwd=app,check=True)
    assert b"index.html" in subprocess.check_output(["zidren","analyze"],cwd=app)
    with serve(["zidren","preview","--port","0"],app) as port:
        assert read(port,"/marker.txt")==b"ok"
        assert b'data-prefetch="hover"' in read(port,"/pricing/")
        read(port,"/pricing?q=1",308)
        read(port,"/missing",404)
        read(port,"/../zidren.toml",400)
