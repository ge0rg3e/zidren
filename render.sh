#!/usr/bin/env bash
set -euo pipefail
"$HOME/.zidren-cli/bin/zidren" deploy --target vercel
test -d dist/vercel/public
if [[ -f dist/vercel/zidren-pages.json ]]; then
  test -s dist/vercel/zidren_pages.rs
  digest=$(sha256sum dist/vercel/zidren_pages.rs dist/vercel/zidren-pages.json | sha256sum | cut -d' ' -f1)
  echo "digest=$digest" >> "$GITHUB_OUTPUT"
else
  echo "digest=static" >> "$GITHUB_OUTPUT"
fi
mv dist/vercel/public public
if [[ -d static ]]; then
  test -z "$(find static -type l -print -quit)"
  cp -R static/. public/
fi
