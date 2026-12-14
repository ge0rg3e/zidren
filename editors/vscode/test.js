const assert = require("node:assert/strict");
const fs = require("node:fs");
const tm = require("vscode-textmate");
const onig = require("vscode-oniguruma");

async function main() {
  const grammar = require("./syntaxes/zidren.tmLanguage.json");
  await onig.loadWASM(fs.readFileSync(require.resolve("vscode-oniguruma/release/onig.wasm")));
  const registry = new tm.Registry({
    onigLib: Promise.resolve(onig),
    // VS Code registers the built-in CSS grammar in its extension host.
    loadGrammar: async name => name === grammar.scopeName ? grammar :
      name === "source.css" ? {scopeName:name, patterns:[]} : null
  });
  const language = await registry.loadGrammar(grammar.scopeName);
  let state = tm.INITIAL;
  for (const [line, word, scope] of [
    ["<script>", "script", "entity.name.tag.zidren"],
    ['  prop title = "Save"', "prop", "storage.type.zidren"],
    ['  prop mut value = ""', "mut", "storage.type.zidren"],
    ["  let mut count = 0", "mut", "storage.type.zidren"],
    ["</script>", "script", "entity.name.tag.zidren"],
    ['<Card title="Count {count}"/>', "Card", "entity.name.type.component.zidren"],
    ['<Card {title} />', "title", "variable.other.zidren"],
    ['<Field bind:value />', "bind:value", "support.function.zidren"],
    ['<input onkeydown:Enter|ctrl|preventDefault={save}/>', "preventDefault", "support.function.zidren"],
    ['<input type="radio" value={1} bind:group={days} />', "bind:group", "support.function.zidren"],
    ['<slot name="title">Default</slot>', "slot", "entity.name.tag.html"],
    ['<zidren:fragment slot="actions">', "zidren:fragment", "keyword.control.zidren"],
    ['</zidren:fragment>', "zidren:fragment", "keyword.control.zidren"],
    ['<input bind:value={count} />', "bind:value", "support.function.zidren"],
    ['<div class:is-active={count > 0} class:open>', "class:is-active", "support.function.zidren"],
    ['<div class:open>', "class:open", "support.function.zidren"],
    ['{#if count > 0}', "#if", "keyword.control.zidren"],
    ['<p>{query.q}</p>', "query", "variable.language.zidren"],
    ['{:else if count == 0}', "if", "keyword.control.zidren"],
    ['{/if}', "/if", "keyword.control.zidren"],
    ['{#each items as item, i (item.id)}', "#each", "keyword.control.zidren"],
    ['{:else}', ":else", "keyword.control.zidren"],
    ['{/each}', "/each", "keyword.control.zidren"],
    ['<style>p { color: red }</style>', "color", "source.css"]
  ]) {
    const result = language.tokenizeLine(line, state);
    state = result.ruleStack;
    const token = result.tokens.find(t => t.startIndex <= line.indexOf(word) && line.indexOf(word) < t.endIndex);
    assert.ok(token.scopes.includes(scope), JSON.stringify({line,token}));
  }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
