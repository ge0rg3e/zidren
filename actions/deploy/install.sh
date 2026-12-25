#!/usr/bin/env bash
set -euo pipefail

asset=zidren-x86_64-unknown-linux-musl
url="https://github.com/zidren-lab/zidren/releases/download/v$CLI_VERSION/$asset"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
curl -fsSL --retry 3 "$url.sha256" -o checksum || {
  echo "::error::Missing Zidren $CLI_VERSION binary checksum. Choose a release with Linux x64 binaries."
  exit 1
}
curl -fsSL --retry 3 "$url" -o "$asset"
sha256sum -c checksum
install -Dm755 "$asset" "$HOME/.zidren-cli/bin/zidren"
