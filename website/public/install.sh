#!/bin/sh
set -eu

install_zidren() (
    case "$(uname -s)/$(uname -m)" in
        Linux/x86_64) target=x86_64-unknown-linux-musl ;;
        Linux/aarch64|Linux/arm64) target=aarch64-unknown-linux-musl ;;
        Darwin/x86_64) target=x86_64-apple-darwin ;;
        Darwin/arm64) target=aarch64-apple-darwin ;;
        *) echo "No Zidren binary for this platform. See https://github.com/zidren-lab/zidren/releases" >&2; exit 1 ;;
    esac
    release=latest/download
    if [ -n "${ZIDREN_VERSION:-}" ]; then
        printf '%s\n' "$ZIDREN_VERSION" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$' || exit 1
        release="download/v$ZIDREN_VERSION"
    fi
    bin="${CARGO_HOME:-$HOME/.cargo}/bin"
    mkdir -p "$bin"
    tmp=$(mktemp -d "$bin/.zidren.XXXXXXXX")
    trap 'rm -rf "$tmp"' EXIT
    asset="zidren-$target"
    url="https://github.com/zidren-lab/zidren/releases/$release/$asset"
    curl -fsSL --retry 3 "$url.sha256" -o "$tmp/checksum"
    curl -fsSL --retry 3 "$url" -o "$tmp/zidren"
    if command -v sha256sum >/dev/null; then
        hash=$(sha256sum < "$tmp/zidren")
    else
        hash=$(shasum -a 256 < "$tmp/zidren")
    fi
    [ "$(cat "$tmp/checksum")" = "${hash%% *}  $asset" ] || {
        echo "Zidren checksum mismatch" >&2
        exit 1
    }
    chmod 755 "$tmp/zidren"
    mv -f "$tmp/zidren" "$bin/zidren"
    echo "Installed $bin/zidren"
    case ":$PATH:" in
        *":$bin:"*) ;;
        *) echo "Add $bin to PATH to use zidren." ;;
    esac
)
install_zidren
