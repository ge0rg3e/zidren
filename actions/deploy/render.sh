#!/usr/bin/env bash
set -euo pipefail
"$HOME/.zidren-cli/bin/zidren" deploy --target vercel
test -d dist/vercel/public
if [[ -f dist/vercel/zidren-pages.json ]]; then
  test -s dist/vercel/zidren_pages.rs
  test -s dist/vercel/zidren-templates.json
fi
mv dist/vercel/public public
if [[ -d static ]]; then
  test -z "$(find static -type l -print -quit)"
  cp -R static/. public/
fi
