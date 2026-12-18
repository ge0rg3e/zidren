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
# The 0.4.6 exporter accepts only rewrites and outputDirectory.
if [[ ! -f zidren.toml ]] && jq -e 'has("git")' vercel.json >/dev/null; then
  original=$(mktemp)
  cp vercel.json "$original"
  trap 'cp "$original" vercel.json && rm -f "$original"' EXIT
  jq 'del(.git)' "$original" > vercel.json
fi
"$HOME/.zidren-cli/bin/zidren" deploy --target vercel --prebuilt
