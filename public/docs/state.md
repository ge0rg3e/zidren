# Client state

## Mutable and derived values

```zidren
<script>
  let mut count = 0
  let doubled = derived(count * 2)
  let mut label = "Total"
  fn increment() {
    count += 1
  }
</script>

<input aria-label="Label" bind:value={label} />
<button onclick={increment}>Add</button>
<button disabled={count == 0} onclick={() => count = 0}>Reset</button>
<p>{label}: {doubled}</p>
```

Each component instance owns its mutable state. A change updates expressions that read the changed binding, including through derived values. Assignments in the same handler run in order and the browser applies their UI changes together. For a condition like `enabled && ready`, changing `ready` has no effect while `enabled` is false.

## Events and bindings

A handler can assign values to mutable names, including compound assignments. Named functions take no arguments. Supported event attributes are `onclick`, `ondblclick`, `oninput`, `onchange`, `onfocus`, `onblur`, `onreset`, `onsubmit`, `ontoggle`, `onkeydown` and `onkeyup`. The binding updates before the control's `oninput` or `ontoggle` handler reads it. This is a restricted expression language. It does not execute arbitrary JavaScript or Rust.

Bind `value` to a string or integer and `checked` to a boolean. Keep reactive arithmetic within the safe integer range of JavaScript. Use [mutable lists](/docs/state.md#mutable-lists) to add, remove and reorder rows. For client-side filtering, bind `hidden` on each row to a reactive expression. Both branches of reactive conditions are present in the browser. Always decide what a user may access in the server handler.

See [the calculator](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/components/Plan.zidren) and [Rust handlers](/docs/handlers.md) for examples.

For state shared between components or pages, see [Stores and context](/docs/stores.md). To read API data, see [Requests and server functions](/docs/requests.md).

## Conditional branches

Use `{:else if}` to check another condition in the same block. The first true condition wins. Finish with one optional `{:else}` for the remaining cases and close the block with `{/if}`.

```zidren
<script>
  let mut seats = 1
</script>

<label>Seats <input type="number" min="1" bind:value={seats} /></label>
{#if seats < 1}
  <p>Choose at least one seat.</p>
{:else if seats == 1}
  <p>Individual plan</p>
{:else if seats <= 10}
  <p>Team plan</p>
{:else}
  <p>Business plan</p>
{/if}
```

In hybrid and client modes, changing the seat count updates the visible branch without a request. Reactive branches can all be present in the browser. Check permissions on the server before sending private data. In server mode, Zidren renders the selected branch on each request.

## Live text search

Bind a search field to local state and hide rows that do not match. This example starts with the URL value from `?q=rust`. Typing filters the loaded list without a request or a page reload.

```zidren
<script>
  let languages = ["Rust", "TypeScript", "Python"]
  let mut search = query.q
  let term = derived(search.trim().to_lowercase())
</script>

<label>Search languages <input type="search" bind:value={search} /></label>
<button disabled={search.is_empty()} onclick={() => search = ""}>Clear</button>
<ul>
  {#each languages as language}
    <li hidden={!language.to_lowercase().contains(term)}>{language}</li>
  {/each}
</ul>
```

Text methods work in server, hybrid and client templates. Live updates require hybrid or client rendering. Matching is literal and case-sensitive. Lowercase both sides to ignore case. An empty search matches every row.

| Expression | Result |
| --- | --- |
| `text.trim()` | Text without leading or trailing Unicode whitespace |
| `text.to_lowercase()`, `text.to_uppercase()` | Text converted to lowercase or uppercase |
| `text.is_empty()` | True for an empty string. Use `text.trim().is_empty()` to include whitespace-only input |
| `text.contains(term)` | True if the text contains the substring |
| `text.starts_with(term)`, `text.ends_with(term)` | True for a matching prefix or suffix |

These methods accept strings. The compiler checks method names and argument counts. A hidden row remains in the browser, so filter private records on the server before rendering the list.

## List and text methods

| Expression | Result |
| --- | --- |
| `items.len()` | Number of items |
| `items.is_empty()` | True for an empty list |
| `items.contains(value)` | Exact membership for strings, integers or booleans. The number `2` and the string `"2"` are distinct. |
| `items.join(", ")` | Combine scalar items with a text separator |
| `text.split(",")` | Split on a literal separator and keep empty fields |
| `text.len()`, `text.split("")` | Count Unicode scalar values or return them as a list |

These methods work in initial renders and reactive expressions. For example, `"one,two".split(",").join(" + ")` returns `"one + two"`. A single emoji can contain several Unicode scalar values.

## Keyboard shortcuts and event modifiers

Use a key after `:` to match a specific key. Append modifiers with `|`. This example previews text locally when you submit the form or press Ctrl+Enter. Escape clears the editor.

```zidren
<script>
  let mut draft = ""
  let mut preview = ""
  fn apply() { preview = draft.trim() }
</script>
<form onsubmit|preventDefault={apply}>
  <textarea aria-label="Draft" bind:value={draft}
    onkeydown:Enter|ctrl|exact|preventDefault={apply}
    onkeyup:Escape={() => draft = ""}></textarea>
  <button>Preview</button>
</form>
<output>{preview}</output>
```

| Modifier | Effect |
| --- | --- |
| `preventDefault` | Cancel a matching browser action, such as a newline or form submission. |
| `stopPropagation` | Keep a matching event from bubbling to ancestors. |
| `self` | Handle events originating on this element only. |
| `once` | Remove the handler after its first match. |
| `ctrl`, `alt`, `shift`, `meta` | Require the specified keyboard modifiers. Use `meta` for Command on macOS. |
| `exact` | Reject extra keyboard modifiers. Use it alone to require none. |
| `noRepeat` | Ignore repeated key presses while the key is held down. |

Key filters accept a single ASCII letter (case insensitive), a digit, or `Enter`, `Escape`, `Tab`, `Space`, `Backspace`, `Delete`, `Insert`, `Home`, `End`, `PageUp`, `PageDown`, `ArrowUp`, `ArrowDown`, `ArrowLeft` or `ArrowRight`. Filtered keyboard handlers ignore events during text composition. Unmatched events keep their native behavior.

These handlers run in hybrid and client modes. Keep a working native form action for submissions that need to reach a server without scripting. Using `onsubmit|preventDefault` also cancels Zidren's enhanced submission.

## Radio buttons and checkbox groups

Use `bind:group` on radio inputs to select one value. On checkboxes it manages a list. A selection made in a child component can update a parent's list through a [mutable prop](/docs/components.md#two-way-component-bindings).

```zidren
<script>
  let mut days = 7
  let mut topics = ["News"]
</script>

<label><input type="radio" name="days" value={1} bind:group={days} /> Daily</label>
<label><input type="radio" name="days" value={7} bind:group={days} /> Weekly</label>
{#each ["News", "Tips", "Events"] as topic}
  <label><input type="checkbox" name="topic" value={topic} bind:group={topics} /> {topic}</label>
{/each}
<p>Every {days} days · {topics.len()} selected · {topics.join(", ")}</p>
<button type="button" disabled={topics.is_empty()} onclick={() => topics = []}>Clear</button>
```

Give each option a distinct value and use the same HTML `name` within a group. Use a different name for each independent radio group in a form. Specify the input type literally. The value can be a string, integer or boolean expression. `bind:group` controls the checked state, so leave off `checked`, `bind:checked` and `bind:value`.

The checkbox list appends new selections in click order. Native forms submit checked controls in document order as strings. Read repeated GET values with `query_all.topic` or use [form.all](/docs/handlers.md#field-validation) in a POST action. Server rendering sets the initial checked attributes even without scripting. Use hybrid or client mode for live summaries and programmatic updates.

## Selects, text areas and reset

Try the [digest builder](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/routes/preferences/page.zidren) at `/preferences` in the Playground. The preview runs locally and sends no email.

```zidren
<script>
  let mut note = "Team news"
  let mut audience = ["Team"]
  let mut open = false
</script>
<form onreset={() => open = false}>
  <label>Intro <textarea name="note" bind:value={note}></textarea></label>
  <details bind:open>
    <summary>Recipients</summary>
    <select aria-label="Audience" multiple name="audience" bind:value={audience}>
      <option value="Team">Team members</option>
      <option value="Leads">Team leads</option>
    </select>
  </details>
  <p>{note} · {audience.join(", ")}</p>
  <button type="reset">Restore defaults</button>
</form>
```

Use a string or integer for a single select and a list of strings for a multiple select. Declare `multiple` statically. User selections in a multiple select follow option order. Use explicit option values when the label differs from the submitted text. Leave the body of a bound textarea empty. Zidren renders the initial text and selected options in server HTML.

In hybrid and client modes a native reset restores the initial values of the form's bound controls, including groups. Cancelling the reset keeps the edits. Use `onreset` for other state such as the open panel above. A `<details>` element exposes its expanded state through `bind:open` and emits `ontoggle` when it changes.

Use `<input type="checkbox" bind:checked={approved} bind:indeterminate={mixed} />` with two mutable booleans for a mixed checkbox. The browser clears the mixed state on user input. Only the checked state affects submission. The mixed appearance needs the browser runtime.

## Mutable lists

In a reactive loop, use the item itself or a direct field such as `(member.id)` as the key. Each key must be a unique string or safe integer. The [release checklist](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/routes/list/page.zidren) uses unique task names. Reversing the list moves the existing rows, including their checkbox state.

```zidren
<script>
  let mut tasks = ["Design", "Engineering"]
  let mut title = ""
  fn add() {
    tasks.push(title.trim())
    title = ""
  }
</script>
<input bind:value={title} />
<button disabled={title.trim().is_empty() || tasks.contains(title.trim())} onclick={add}>Add</button>
<button onclick={() => tasks.reverse()}>Reverse</button>
<button onclick={() => tasks.clear()}>Clear</button>
{#each tasks as task, i (task)}
  <label><input type="checkbox" />{task}</label>
  <button onclick={() => tasks.remove(i)}>Remove</button>
{:else}
  <p>No tasks yet.</p>
{/each}
```

Omit the key for positional updates. The index is zero-based. Use a new array assignment to replace the entire list.

Try the [Release checklist](http://127.0.0.1:3000/list) after starting `zidren dev` in `examples/playground`. Check a task, reverse the order and confirm that the same task remains checked.

## Row numbers and empty lists

Use the optional second binding in `{#each}` for the zero-based position of a row. Add `{:else}` to render a message once when the list is empty. Try this page with `?tag=Rust&tag=Zidren`, then remove the query string.

```zidren
{#each query_all.tag as tag, i}
  <p>{i + 1}. {tag}</p>
{:else}
  <p>No tags yet.</p>
{/each}
```

In a keyed list, use `{#each data.members as member, i (member.id)}`. The ID preserves row state when members move. The index follows the current order. Nested lists start counting at zero again. The empty branch can use outer bindings, including those from a parent loop. The current item and index exist only in the key and row body.

Zidren checks the source list on each render, including after a server action. Hiding every row with a local search leaves the list populated. Use a separate message for a search with no matches.

## Keyed lists

In Studio, the TaskEditor component owns a mutable draft. When a server action can insert, remove or reorder records, give each row a stable key. The [Studio example](/docs/sessions.md) uses the database ID so each task keeps its own draft title when completing a task moves it down the list.

```zidren
{#each data.tasks as task (task.id)}
  <article>
    <span>{task.title}</span>
    <TaskEditor id={task.id} title={task.title} form={form} />
  </article>
{/each}
```

Use an immutable string or integer unique within the current list. Keys can repeat in separate lists or under different keyed parents. Duplicate keys in one list cause a render error. Keys appear in the browser, so choose public values.

On in-place updates, Zidren matches the row's elements and child component state by key. Removing a row discards its state. Changing the key starts a fresh row. Navigation, session changes and full reloads reset local state. Plain `{#each items as item}` uses positional matching.

In Studio, open **Task options**, edit the title, close the panel and check the task. Reopen its options to see the draft. **Undo** restores the saved title and **Save** writes it to SQLite.
