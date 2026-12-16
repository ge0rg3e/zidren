# Zidren DevTools extension

1. Build or install the current Zidren CLI and run `zidren dev` in a project.
2. Open `chrome://extensions`.
3. Enable **Developer mode**.
4. Choose **Load unpacked** and select this directory.
5. Open the project in Chrome, press `F12`, then choose the **Zidren** tab.

The panel reads the development-only `window.__zidrenDevtools` bridge. It does
not load on production pages because the bridge is injected only by the
development runtime.
