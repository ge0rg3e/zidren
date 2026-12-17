# Zidren DevTools extension

1. Build or install the current Zidren CLI and run `zidren dev` in a project.
2. Open `chrome://extensions`.
3. Enable **Developer mode**.
4. Choose **Load unpacked** and select this directory.
5. Open the project in Chrome, press `F12`, then choose the **Zidren** tab.

After updating, reload the unpacked extension, close and reopen DevTools, then restart the app with the matching CLI. From the repository root in PowerShell, try the two independent Plan instances at [the pricing page](http://127.0.0.1:3005/pricing).

```powershell
cargo build --locked -p zidren-cli
cd examples/playground
..\..\target\debug\zidren.exe dev --port 3005
```

- Select a component or one of its elements. The sidebar tracks the owning component's props and state. Events list Zidren handlers. Use `$n` in the console for the selected element or component description if the page has no existing `$n`.
- Use the pointer to pick an element, Escape to cancel, the eye to toggle highlighting and the chip to hide DOM nodes. Search by name, attribute or value. Enter and Shift+Enter cycle through matches.
- Double-click an underlined scalar, type a value and press Enter. Escape cancels. Derived values are read-only. Edits trigger normal application effects.
- The panel reads the local development bridge every 400 ms while visible. It shows up to 5,000 nodes. Server-only pages have no bridge. Unbound server expressions use a placeholder. The inspector does not capture network traffic or request backend diagnostics.

Run `python tests/devtools.py` from the repository root with the current CLI on PATH and Playwright Chromium installed. The test runs the panel and Playground in separate browser pages and substitutes a local adapter for Chrome's inspectedWindow.eval.
