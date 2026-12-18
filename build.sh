#!/usr/bin/env bash
set -euo pipefail

out=dist/vercel-prebuilt/.vercel/output
if [[ "$CACHE_HIT" == true ]]; then
  test -s "$out/functions/api.func/executable"
  test -f "$out/config.json"
  test ! -e "$out/static"
  test -z "$(find public -type l -print -quit)"
  cp -R public "$out/static"
  echo "Reused the Rust function and refreshed public assets."
  exit 0
fi

if ! command -v musl-gcc >/dev/null; then
  sudo apt-get update -qq
  sudo apt-get install -y musl-tools
fi
rustup target add x86_64-unknown-linux-musl
# Package the generated pages with the application's own Rust entry point.
if [[ "${KIND:-}" == custom || ! -f zidren.toml ]]; then
  backup=$(mktemp -d)
  cp vercel.json "$backup/vercel.json"
  restore() {
    cp "$backup/vercel.json" vercel.json
    if [[ -f "$backup/pages" ]]; then rm -f zidren-pages.json; fi
    if [[ -f "$backup/zidren.toml" ]]; then mv "$backup/zidren.toml" .; fi
    rm -rf "$backup"
  }
  trap restore EXIT
  if [[ "${KIND:-}" == custom ]]; then mv zidren.toml "$backup/"; fi
  if [[ "${KIND:-}" == custom && -f dist/vercel/zidren-pages.json ]]; then
    test ! -e zidren-pages.json
    cp dist/vercel/zidren-pages.json zidren-pages.json
    touch "$backup/pages"
    export ZIDREN_VERCEL_PAGES="$PWD/dist/vercel/zidren_pages.rs"
  fi
  jq 'del(.git)' "$backup/vercel.json" > vercel.json
fi
"$HOME/.zidren-cli/bin/zidren" deploy --target vercel --prebuilt
