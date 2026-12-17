"""Regression checks for mixed static and request-time rendering."""
import tempfile
import time
import subprocess
from pathlib import Path
from smoke import read, serve

with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    (root/"app/routes/search").mkdir(parents=True)
    (root/"app/routes/page.zidren").write_text("<p>{data.title}</p>")
    (root/"app/routes/search/page.zidren").write_text("<p>{query.q}</p>")
    (root/"zidren.toml").write_text('name="Demo"\n[hybrid]\npaths=["/"]\nrevalidate=1\ndata={"/"="feed.json"}')
    feed = root/"feed.json"
    feed.write_text('{"title":"initial"}')
    subprocess.run(["zidren","build","--static"],cwd=root,check=True)
    assert "initial" in (root/"dist/static/index.html").read_text()
    with serve(["zidren","dev","--port","0"],root) as port:
        assert b">initial</p>" in read(port,"/")
        assert b"live" in read(port,"/search?q=live")
        feed.write_text('{"title":"new"}')
        time.sleep(1.1)
        assert b">new</p>" in read(port,"/")
        feed.write_text("invalid")
        time.sleep(1.1)
        assert b">new</p>" in read(port,"/")
