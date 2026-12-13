"""Verify Studio's opt-in sign-in links and callback checks without provider credentials."""
import os
import subprocess
import tempfile
from http.client import HTTPConnection
from pathlib import Path
from urllib.parse import parse_qs, urlsplit

from studio import Browser, serve


def main():
    binary = Path("examples/studio/dist/zidren-app" + (".exe" if os.name == "nt" else "")).resolve()
    with tempfile.TemporaryDirectory() as tmp:
        env = {k:v for k,v in os.environ.items() if not k.startswith("ZIDREN_")}
        env.update(HOST="127.0.0.1", PORT="0", ZIDREN_DB=str(Path(tmp)/"studio.sqlite3"))
        subprocess.run([binary, "migrate"], env=env, check=True)
        with serve(binary, env) as port:
            browser = Browser(port)
            assert "Continue with" not in browser.request()
            browser.request(path="/_zidren/auth/github", status=404)
        env.update(ZIDREN_AUTH_PROVIDERS="github,google", ZIDREN_AUTH_URL="http://127.0.0.1:3000",
                   ZIDREN_GITHUB_CLIENT_ID="id1", ZIDREN_GITHUB_CLIENT_SECRET="never-expose",
                   ZIDREN_GOOGLE_CLIENT_ID="id2")
        failed = subprocess.run([binary], env=env, timeout=10, capture_output=True)
        assert failed.returncode and b"ZIDREN_GOOGLE_CLIENT_SECRET" in failed.stderr
        assert b"never-expose" not in failed.stderr
        env["ZIDREN_GOOGLE_CLIENT_SECRET"] = "private-google"
        with serve(binary, env) as port:
            browser = Browser(port)
            html = browser.request()
            assert html.index("Continue with GitHub") < html.index("Continue with Google")
            assert "Continue with Discord" not in html and "never-expose" not in html
            conn = HTTPConnection("127.0.0.1",port,timeout=10)
            conn.request("GET","/_zidren/auth/github",headers={"Cookie":browser.cookie})
            response = conn.getresponse()
            assert response.status == 303 and "no-store" in response.getheader("Cache-Control")
            location = response.getheader("Location")
            assert "never-expose" not in location
            conn.close()
            url = urlsplit(location)
            assert url.netloc == "github.com"
            fields = parse_qs(url.query)
            assert fields["redirect_uri"] == ["http://127.0.0.1:3000/_zidren/auth/github/callback"]
            assert fields["code_challenge_method"] == ["S256"]
            cancel = "/callback?error=access_denied&state=" + fields["state"][0]
            Browser(port).request(path="/_zidren/auth/github"+cancel, status=403)
            browser.request(path="/_zidren/auth/google"+cancel, status=403)
            browser.request(path="/_zidren/auth/github"+cancel, status=400)
            browser.request(path="/_zidren/auth/github"+cancel, status=403)
    print("Provider selection, secret isolation, PKCE and callback binding passed.")


if __name__ == "__main__":
    main()
