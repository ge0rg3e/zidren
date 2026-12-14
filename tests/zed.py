"""Check Zed queries against the grammar pinned in editors/zed/extension.toml.

Run from the repository root in a Python 3.11+ virtual environment.
    python -m pip install tree-sitter==0.25.2
    python tests/zed.py --install-grammar
    python tests/zed.py
"""
import subprocess
import sys
import tomllib
from pathlib import Path


extension = Path(__file__).resolve().parents[1] / "editors/zed"
manifest = tomllib.loads((extension / "extension.toml").read_text(encoding="utf-8"))
grammar = manifest["grammars"]["svelte"]

if __name__ == "__main__" and sys.argv[1:] == ["--install-grammar"]:
    url = f"git+{grammar['repository']}@{grammar['rev']}"
    subprocess.run([sys.executable, "-m", "pip", "install", "--force-reinstall", url], check=True)
    sys.exit(0)


def main():
    import tree_sitter_svelte
    from tree_sitter import Language, Parser, Query, QueryCursor

    language = Language(tree_sitter_svelte.language())
    parser = Parser(language)
    fixture = b"""<script>
  prop label = "Save"
  prop mut checked = false
  let mut count = 0
</script>
<zidren:head title={label} />
<Card {label} />
<Panel><zidren:fragment slot="actions">Save</zidren:fragment></Panel>
<slot name="title">Default</slot>
<Switch bind:checked />
<input onkeydown:Enter|ctrl|preventDefault={save} />
<div class:open class:is-active={count == 1}></div>
{#if count > 0}<Card title={label} />{:else if count == 0}Zero{:else}Negative{/if}
{#each items as item, i (item.id)}<p>{i + 1}</p>{:else}Empty{/each}
<style>p { color: red }</style>"""
    tree = parser.parse(fixture)
    assert not tree.root_node.has_error
    captures = {}
    for path in (extension / "languages/zidren").glob("*.scm"):
        query = Query(language, path.read_text(encoding="utf-8"))
        groups = QueryCursor(query).captures(tree.root_node)
        captures[path.stem] = {key: {node.text.strip() for node in nodes}
                               for key, nodes in groups.items()}
    assert b"Card" in captures["highlights"]["type"]
    assert b"count == 1" in captures["injections"]["content"]
    assert {b"if", b"each", b"else", b"zidren:head", b"zidren:fragment"} <= captures["highlights"]["keyword"]
    assert b"slot" in captures["highlights"]["attribute"]
    assert any(b"preventDefault" in word for word in captures["highlights"]["keyword"])
    assert {b"Card", b"script", b"style"} <= captures["outline"]["name"]
    assert {b"count > 0", b"count == 0", b"label", b"p { color: red }",
            b'prop label = "Save"\n  prop mut checked = false\n  let mut count = 0'} <= captures["injections"]["content"]
    assert b"{" in captures["brackets"]["open"] and b"}" in captures["brackets"]["close"]
    assert captures["indents"]["indent"]

    paths = [path for folder in ("examples", "templates")
             for path in (extension.parents[1] / folder).glob("*/app/**/*.zidren")]
    assert paths
    for path in paths:
        assert not parser.parse(path.read_bytes()).root_node.has_error, path
    print(f"Zed syntax queries and {len(paths)} example and template files passed.")


if __name__ == "__main__":
    main()
