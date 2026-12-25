"""Verify the final GitHub Pages artifact before publishing it."""
from pathlib import Path
from xml.etree import ElementTree

root = Path("dist/static")
site = "https://zidren.org/"
image = site + "og-image.png"
assert (root / "og-image.png").read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
assert f"Sitemap: {site}sitemap.xml" in (root / "robots.txt").read_text()
urls = [node.text for node in ElementTree.parse(root / "sitemap.xml").iterfind(".//{*}loc")]
expected = []
for page in root.rglob("index.html"):
    url = site + page.relative_to(root).as_posix().removesuffix("index.html")
    expected.append(url)
    head = page.read_text(encoding="utf-8").split("</head>", 1)[0]
    for tag in (
        f'<link rel="canonical" href="{url}">',
        f'<meta property="og:url" content="{url}">',
        f'<meta property="og:image" content="{image}">',
        f'<meta name="twitter:image" content="{image}">',
        '<meta name="twitter:card" content="summary_large_image">',
    ):
        assert head.count(tag) == 1, (page, tag)
assert sorted(urls) == sorted(expected), (set(urls) ^ set(expected), len(urls), len(expected))
print(f"Verified sitemap, canonical URLs and social previews for {len(urls)} pages")
