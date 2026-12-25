#!/usr/bin/env bash
set -euo pipefail

out=dist/vercel-prebuilt/.vercel/output
cache="$HOME/.zidren-cli/function"
if [[ "$CACHE_HIT" == true ]]; then
  test -s "$cache/executable"
  test -f "$cache/.vc-config.json"
  export ZIDREN_CACHED_FUNCTION="$cache"
else
  if ! command -v musl-gcc >/dev/null; then
    sudo apt-get update -qq
    sudo apt-get install -y musl-tools
  fi
  rustup target add x86_64-unknown-linux-musl
fi
# Package the generated pages with the application's own Rust entry point.
if [[ "${KIND:-}" == custom || ! -f zidren.toml ]]; then
  backup=$(mktemp -d)
  cp vercel.json "$backup/vercel.json"
  restore() {
    cp "$backup/vercel.json" vercel.json
    if [[ -f "$backup/pages" ]]; then rm -f zidren-pages.json zidren-templates.json; fi
    if [[ -f "$backup/zidren.toml" ]]; then mv "$backup/zidren.toml" .; fi
    rm -rf "$backup"
  }
  trap restore EXIT
  if [[ "${KIND:-}" == custom ]]; then mv zidren.toml "$backup/"; fi
  if [[ "${KIND:-}" == custom && -f dist/vercel/zidren-pages.json ]]; then
    test ! -e zidren-pages.json
    test ! -e zidren-templates.json
    cp dist/vercel/zidren-pages.json zidren-pages.json
    touch "$backup/pages"
    cp dist/vercel/zidren-templates.json zidren-templates.json
    export ZIDREN_VERCEL_PAGES="$PWD/dist/vercel/zidren_pages.rs"
  fi
  jq 'del(.git)' "$backup/vercel.json" > vercel.json
fi
"$HOME/.zidren-cli/bin/zidren" deploy --target vercel --prebuilt

if [[ "$CACHE_HIT" != true && -d "$out/functions/api.func" ]]; then
  mkdir -p "$cache"
  cp "$out/functions/api.func/"{executable,.vc-config.json} "$cache/"
fi
