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

State belongs to each component instance. Assignments run in order. The browser batches updates and recalculates only expressions that read changed values.

## Events and bindings

Handlers support assignments and compound assignments. Named functions take no arguments. Templates accept Zidren expressions only.

Supported events include `onclick`, `ondblclick`, `oninput`, `onchange`, `onfocus`, `onblur`, `onreset`, `onsubmit`, `ontoggle`, `onkeydown` and `onkeyup`. Bindings update before `oninput` and `ontoggle`.

Bind `value` to a string or integer and `checked` to a boolean. Stay within JavaScript’s safe integer range.

See [shared state](/docs/stores.md), [requests](/docs/requests.md) and [Rust handlers](/docs/handlers.md).

## Conditional branches

The first matching branch wins. Hybrid and client pages switch branches locally. Server pages render one branch per request.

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

Reactive branches can all reach the browser. Check permissions on the server before sending private data.

## Live text search

Start with `?q=rust`. In hybrid or client mode, typing hides unmatched rows locally.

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

Matching is literal and case-sensitive. Lowercase both strings to ignore case. An empty query matches all rows.

| Expression | Result |
| --- | --- |
| `text.trim()` | Text without leading or trailing Unicode whitespace |
| `text.to_lowercase()`, `text.to_uppercase()` | Text converted to lowercase or uppercase |
| `text.is_empty()` | True for an empty string. Use `text.trim().is_empty()` to include whitespace-only input |
| `text.contains(term)` | True if the text contains the substring |
| `text.starts_with(term)`, `text.ends_with(term)` | True for a matching prefix or suffix |

Hidden rows remain in the browser.

## List and text methods

| Expression | Result |
| --- | --- |
| `items.len()` | Number of items |
| `items.is_empty()` | True for an empty list |
| `items.contains(value)` | Exact membership for strings, integers or booleans. The number `2` and the string `"2"` are distinct. |
| `items.join(", ")` | Combine scalar items with a text separator |
| `text.split(",")` | Split on a literal separator and keep empty fields |
| `text.len()`, `text.split("")` | Count Unicode scalar values or return them as a list |

These methods work during initial rendering and reactive updates. One emoji can contain several Unicode scalar values.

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

Use a unique string or safe integer as the key. Choose the item itself or a direct field such as `(member.id)`. Omit the key for positional updates.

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

Assign a new array to replace the list. In the [release checklist](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/routes/list/page.zidren), reversing the list keeps each checkbox with its task.

## Row numbers and empty lists

The second binding is a zero-based index. Try `?tag=Rust&tag=Zidren`, then remove the query string.

```zidren
{#each query_all.tag as tag, i}
  <p>{i + 1}. {tag}</p>
{:else}
  <p>No tags yet.</p>
{/each}
```

Each nested loop starts at zero. In `{#each data.members as member, i (member.id)}`, the index follows the current order.

`{:else}` runs only for an empty source list. It can read outer bindings. Hiding every row leaves the list populated.

## Keyed lists

A stable key keeps local edits with a record when a server action reorders rows. [Studio](/docs/sessions.md) uses each task’s database ID.

```zidren
{#each data.tasks as task (task.id)}
  <article>
    <span>{task.title}</span>
    <TaskEditor id={task.id} title={task.title} form={form} />
  </article>
{/each}
```

Keys are public. Duplicates within one list cause a render error. Removing a row or changing its key discards its state. Navigation, session changes and reloads reset local state.
