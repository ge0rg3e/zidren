#!/usr/bin/env bash
set -euo pipefail

out=dist/vercel-prebuilt/.vercel/output
if [[ "${KIND:-}" == custom ]]; then
  "$HOME/.zidren-cli/bin/zidren" deploy --target vercel
  test -s dist/vercel/public/index.html
  mv dist/vercel/public public
  if [[ -d static ]]; then
    test -z "$(find static -type l -print -quit)"
    cp -R static/. public/
  fi
fi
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
    if [[ -f "$backup/zidren.toml" ]]; then mv "$backup/zidren.toml" .; fi
    rm -rf "$backup"
  }
  trap restore EXIT
  if [[ "${KIND:-}" == custom ]]; then mv zidren.toml "$backup/"; fi
  jq 'del(.git)' "$backup/vercel.json" > vercel.json
fi
"$HOME/.zidren-cli/bin/zidren" deploy --target vercel --prebuilt
