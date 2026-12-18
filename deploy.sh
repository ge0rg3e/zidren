#!/usr/bin/env bash
set -euo pipefail
: "${VERCEL_TOKEN:?Missing VERCEL_TOKEN}" "${VERCEL_ORG_ID:?Missing VERCEL_ORG_ID}" "${VERCEL_PROJECT_ID:?Missing VERCEL_PROJECT_ID}"

args=(deploy --prebuilt --yes --json)
case "$TARGET" in
  production) args+=(--prod) ;;
  preview) ;;
  *) echo "::error::Invalid deployment target"; exit 1 ;;
esac

out=dist/vercel-prebuilt/.vercel/output
test -s "$out/config.json"
test -z "$(find "$out" -type l -print -quit)"
stage=$(mktemp -d "$RUNNER_TEMP/zidren-deploy.XXXXXXXX")
mkdir "$stage/.vercel"
cp -R "$out" "$stage/.vercel/output"
cd "$stage"
if [[ -f .vercel/output/functions/api.func/executable ]]; then
  chmod +x .vercel/output/functions/api.func/executable
fi

# Vercel reads project IDs and authentication from the environment.
cli="$RUNNER_TEMP/zidren-vercel-cli/node_modules/.bin/vercel"
result=$(mktemp "$RUNNER_TEMP/vercel-result.XXXXXXXX")
"$cli" "${args[@]}" > "$result"
node - "$result" <<'NODE'
const fs = require('node:fs')
const result = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'))
const value = result.url ?? result.deployment?.url ?? result.result?.url ?? result.data?.url
if (typeof value !== 'string' || !value || /\s/.test(value)) throw Error('Missing Vercel deployment URL')
const url = new URL(value.startsWith('https://') ? value : 'https://' + value)
if (url.protocol !== 'https:' || url.username || url.password) throw Error('Invalid Vercel deployment URL')
fs.appendFileSync(process.env.GITHUB_OUTPUT, 'url=' + url.origin + '\n')
console.log('Deployment: ' + url.origin)
NODE
