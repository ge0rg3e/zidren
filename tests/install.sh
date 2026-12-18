#!/bin/sh
# Exercise the installer offline without touching the actual Cargo home.
set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export CARGO_HOME="$tmp/cargo home" ZIDREN_VERSION=0.4.6
mkdir "$tmp/bin"
export PATH="$tmp/bin:$PATH"
cat > "$tmp/bin/uname" <<'EOF'
#!/bin/sh
case "$1" in
    -s) echo Linux ;;
    -m) echo x86_64 ;;
esac
EOF
cat > "$tmp/bin/curl" <<'EOF'
#!/bin/sh
asset=zidren-x86_64-unknown-linux-musl
url="https://github.com/zidren-lab/zidren/releases/download/v0.4.6/$asset"
case "$4" in
    "$url.sha256") printf '%s  %s\n' "$(printf binary | sha256sum | cut -c1-64)" "$asset" > "$6" ;;
    "$url") printf '%s' "${PAYLOAD:-binary}" > "$6" ;;
    *) exit 1 ;;
esac
EOF
chmod +x "$tmp/bin/"*
sh scripts/install.sh
cli="$CARGO_HOME/bin/zidren"
test "$(cat "$cli")" = binary
if PAYLOAD=corrupt sh scripts/install.sh; then exit 1; fi
test "$(cat "$cli")" = binary
