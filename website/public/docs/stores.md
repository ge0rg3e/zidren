# Stores and context

Use `let mut` for state owned by a single component and [bind a prop](/docs/components.md#two-way-component-bindings) for direct parent and child edits. A store shares a value by name. Context makes a value available to a subtree.

## Share a value with a child

```zidren
<script>
  let mut seats = store("seats", 3)
  let mut currency = context("currency", "USD")
  let mut large = false
  fn classify() { large = seats > 5 }
  effect(classify)
</script>
<SeatPicker />
<p>{seats} seats · {#if large}Large team{:else}Small team{/if}</p>
```

Save the following child as `app/components/SeatPicker.zidren` and the parent above as `app/routes/page.zidren`.

```zidren
<script>
  let mut count = store("seats")
  let mut unit = context("currency")
</script>
<label>Seats ({unit}) <input type="number" bind:value={count} /></label>
```

Type 8 in the picker. The parent displays **8 seats · Large team** because `count` and `seats` point to the same store. The label reads **Seats (USD)** because the child inherits the currency.

## Choose a scope

| Declaration | Scope |
| --- | --- |
| `let mut seats = 3` | One component instance |
| `let mut seats = store("seats", 3)` | A named value shared across components and ordinary client navigation in this tab |
| `let mut currency = context("currency", "USD")` | The current component and its descendants. A nested provider can supply a different currency. |

Declare stores and context with `let mut` and a literal name like `"seatCount"`. Provide a default before reading or rendering fails. Initialize stores on each entry route. The first initializer wins. Keep types consistent.

Reloads, session resets and organization switches clear client state. Keep private data on the server.

## Reactive effects

Define handlers before `on_mount`, `effect` and `on_destroy`. Browser effects track reads. Avoid writing to their dependencies. Replacing the page program runs cleanup and mounts again. Declare hooks and resources outside reactive lists.

## Lifecycle hooks

Put this example in `app/routes/counter/page.zidren`. In a hybrid or client page, the first mount changes the label to **Ready**. Click **Add** twice to change the label from **Small team** to **Large team**. Follow the link and return using client navigation. The store retains the number of seats and the cleanup handler records the last count.

```zidren
<script>
  let mut seats = store("counterSeats", 4)
  let mut previous = store("lastSeats", 0)
  let mut ready = false
  let mut large = false
  fn start() { ready = true }
  fn classify() { large = seats > 5 }
  fn leave() { previous = seats }
  on_mount(start)
  effect(classify)
  on_destroy(leave)
</script>
{#if ready}<p>Ready</p>{/if}
<p>{seats} seats · {#if large}Large team{:else}Small team{/if}</p>
<p>Last visit ended with {previous} seats.</p>
<button onclick={() => seats += 1}>Add</button>
<a href="/">Home</a>
```

## Try it in Launch

Run `zidren dev` in `examples/launch` and open [Launch](http://127.0.0.1:3015/). Set the seat count to 12, open **View seat summary** and use Back. Both routes use the store named `seats`. Reload the browser to start again at 3. See [Requests and server functions](/docs/requests.md) for the quote calculation.
