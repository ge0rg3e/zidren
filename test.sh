#!/usr/bin/env bash
# Exercise the action steps without a Vercel account, network or Rust compiler.
set -euo pipefail
action=$(pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export RUNNER_TEMP="$tmp" GITHUB_OUTPUT="$tmp/output"
export TOKEN_SET=true TEAM_SET=true PROJECT_SET=true TARGET=preview
export CLI_VERSION=0.4.6 RUNNER_OS=Linux RUNNER_ARCH=X64
export HOME="$tmp/home"
curl() {
  local asset=zidren-x86_64-unknown-linux-musl
  local url="https://github.com/zidren-lab/zidren/releases/download/v0.4.6/$asset"
  case "$4" in
    "$url.sha256") printf '%s  %s\n' "$(printf binary | sha256sum | cut -c1-64)" "$asset" > "$6" ;;
    "$url") printf '%s' "${PAYLOAD:-binary}" > "$6" ;;
    *) return 1 ;;
  esac
}
export -f curl
bash "$action/install.sh"
cli="$HOME/.zidren-cli/bin/zidren"
test "$(cat "$cli")" = binary
if PAYLOAD=corrupt bash "$action/install.sh"; then exit 1; fi
test "$(cat "$cli")" = binary
unset -f curl
mkdir "$tmp/app"
cd "$tmp/app"
git init -q
mkdir -p api public
touch Cargo.toml api/index.rs
echo '{}' > vercel.json
echo hello > public/index.html
git add .
key() {
  bash "$action/inputs.sh"
  tail -n 1 "$GITHUB_OUTPUT"
}
first=$(key)
echo world > public/index.html
git add public
test "$first" = "$(key)"
echo change > api/index.rs
git add api
test "$first" != "$(key)"
if TOKEN_SET=false bash "$action/inputs.sh"; then exit 1; fi

out=dist/vercel-prebuilt/.vercel/output
cache="$HOME/.zidren-cli/function"
mkdir -p "$cache"
echo binary > "$cache/executable"
echo '{}' > "$cache/.vc-config.json"
jq() { cat "$2"; }
export -f jq
cat > "$cli" <<'STUB'
#!/usr/bin/env bash
set -eu
if [[ "$*" == "deploy --target vercel" ]]; then
  mkdir -p dist/vercel/public
  cp app/routes/page.zidren dist/vercel/public/index.html
  echo '["/user/[id]"]' > dist/vercel/zidren-pages.json
  echo 'fn build_pages() {}' > dist/vercel/zidren_pages.rs
  echo updated > dist/vercel/zidren-templates.json
  exit 0
fi
test "$*" = "deploy --target vercel --prebuilt"
out=dist/vercel-prebuilt/.vercel/output
mkdir -p "$out/functions/api.func"
cp "$ZIDREN_CACHED_FUNCTION/executable" "$out/functions/api.func/"
cp -R public "$out/static"
echo '{"version":3}' > "$out/config.json"
if [[ -f zidren-pages.json ]]; then
  test -s "$ZIDREN_VERCEL_PAGES"
  cp zidren-templates.json "$out/functions/api.func/"
fi
STUB
chmod +x "$cli"
CACHE_HIT=true bash "$action/build.sh"
test "$(cat "$out/static/index.html")" = world
test "$(cat "$out/functions/api.func/executable")" = binary
echo private > dist/vercel-prebuilt/.env
bin="$tmp/zidren-vercel-cli/node_modules/.bin"
mkdir -p "$bin"
cat > "$bin/vercel" <<'STUB'
#!/usr/bin/env bash
set -eu
test -f .vercel/output/config.json
test -f .vercel/output/static/index.html
test -f .vercel/output/functions/api.func/executable
test ! -e Cargo.toml
test ! -e .env
test "$(ls -A)" = .vercel
test "$VERCEL_PROJECT_ID" = project
test "$VERCEL_ORG_ID" = team
test "$VERCEL_TOKEN" = dummy
echo "$*" > "$RUNNER_TEMP/args"
echo '{"url":"example.vercel.app"}'
STUB
chmod +x "$bin/vercel"
export VERCEL_TOKEN=dummy VERCEL_PROJECT_ID=project VERCEL_ORG_ID=team
bash "$action/deploy.sh"
test "$(cat "$tmp/args")" = 'deploy --prebuilt --yes --json'
test "$(tail -n 1 "$GITHUB_OUTPUT")" = url=https://example.vercel.app
TARGET=production bash "$action/deploy.sh"
test "$(cat "$tmp/args")" = 'deploy --prebuilt --yes --json --prod'
if TARGET=invalid bash "$action/deploy.sh"; then exit 1; fi

# Rebuild the pages from source even when the custom Rust function is cached.
mkdir -p "$tmp/custom/app/routes" "$tmp/custom/api" "$tmp/custom/static/lab"
cd "$tmp/custom"
git init -q
touch Cargo.toml api/index.rs zidren.toml vercel.json
echo lab > static/lab/index.html
echo original > app/routes/page.zidren
git add .
export CUSTOM_BACKEND=true
first=$(key)
echo edited > app/routes/page.zidren
git add .
test "$first" = "$(key)"
mkdir -p 'app/routes/user/[id]' app/components
echo page > 'app/routes/user/[id]/page.zidren'
echo style > app/global.css
echo component > app/components/Card.zidren
echo markup > app/example.html
git add .
test "$first" = "$(key)"
echo rust > api/index.rs
git add .
test "$first" != "$(key)"
next=$(key)
echo dependency > Cargo.toml
git add .
test "$next" != "$(key)"
echo cached > "$cache/executable"
bash "$action/render.sh"
KIND=custom CACHE_HIT=true bash "$action/build.sh"
test "$(cat "$out/static/index.html")" = edited
test "$(cat "$out/static/lab/index.html")" = lab
test "$(cat "$out/functions/api.func/executable")" = cached
test "$(cat "$out/functions/api.func/zidren-templates.json")" = updated
test -f zidren.toml
test ! -e zidren-pages.json
test ! -e zidren-templates.json
echo 'Offline checks passed'
