# Development

## Live updates

Run `zidren dev` and open the printed URL. On a hybrid or client page, edit a heading or scoped style and save. Zidren compiles the change and updates the open document. It waits for pending actions, preserves scroll and tries to restore focus to the active element.

The browser shows a diagnostic over the last working page if a template fails to compile. Fix the file and save to clear the error. Try changing a binding to `{unknown}` and back in the [counter](/docs/installation.md#try-a-counter).

## When to restart

| Change | Next step |
| --- | --- |
| Component, page or layout | Save the .zidren file. Reload manually on a server-only page |
| External script | Reload the document to run the new code |
| Rust handlers, middleware, shared Rust, port or environment | Restart `zidren dev` |
| SQL migration | Restart for SQLite. Run `zidren db migrate` explicitly for a remote schema |
| Production code or public files | Run `zidren build` again and deploy the new executable |

## Troubleshooting

- **A form reloads the document.** Check the page mode, JavaScript availability and `action={actions.name}`. An enhanced POST works independently of the navigation setting. GET forms use [client navigation](/docs/navigation.md) by default. Check for `data-reload` or `navigation = false`.
- **Drafts move to another row.** Use a unique, stable [key](/docs/state.md#keyed-lists) for each record.
- **No local emails.** Request a new code in loopback development, then run `zidren mail` inside the app or specify its directory.
- **Missing zidren.toml.** Run commands in the directory containing the project file. Check [configuration](/docs/configuration.md).
- **Database connection failed.** Check the driver, database name, host and certificate. Run `zidren db check`. A new local SQLite file needs an initial migration.

## Browser tests with Playwright

Install Playwright and its Chromium browser in the Python environment that will run your tests. Set `PYTHON` to the interpreter path if needed.

```sh
python -m pip install playwright
python -m playwright install chromium
```

For the [multilingual books page](/docs/routing.md#translations-and-multilingual-routes), save this test as `tests/browser/books.py`.

```python
page.goto("/en/books")
expect(page.locator("h1")).to_have_text("Books")
page.locator('a[href="/ro/books"]').click()
expect(page.locator("html")).to_have_attribute("lang", "ro")
expect(page.locator("h1")).to_have_text("Cărți")
```

Run the suite from the project root.

```sh
zidren test --browser
zidren test --browser books
zidren test --browser --list
zidren test --browser --watch
```

Each Python file directly under `tests/browser` runs in headless Chromium against an isolated test server. Zidren supplies `page`, `base_url` and `expect`. Failed assertions and uncaught page errors fail the test. Prefix helper filenames with an underscore to exclude them from discovery. Run trusted scripts only, since they can access the network.

## Verify before release

Run `zidren check` to validate routes, components, styles and native handlers. Exercise dynamic URLs, invalid forms, a signed-out request and two separate users. Run the [standalone build](/docs/deployment.md) against test storage to catch deployment differences.
