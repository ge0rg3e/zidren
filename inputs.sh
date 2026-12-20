#!/usr/bin/env bash
set -euo pipefail

if [[ "${PLATFORM:-vercel}" == cloudflare ]]; then
  [[ "${CF_TOKEN_SET:-false}" == true && "${CF_ACCOUNT_SET:-false}" == true ]] || { echo "::error::Set Cloudflare API token and account ID secrets."; exit 1; }
elif [[ "$TOKEN_SET" != true || "$TEAM_SET" != true || "$PROJECT_SET" != true ]]; then
  echo "::error::Set VERCEL_TOKEN, VERCEL_ORG_ID and VERCEL_PROJECT_ID in GitHub Secrets."
  exit 1
fi
[[ "$TARGET" == preview || "$TARGET" == production ]] || { echo "::error::Invalid target"; exit 1; }
[[ "$CLI_VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "::error::Use an exact Zidren version"; exit 1; }
[[ "$RUNNER_OS" == Linux && "$RUNNER_ARCH" == X64 ]] || { echo "::error::Use a Linux x64 runner"; exit 1; }

if [[ "${CUSTOM_BACKEND:-false}" == true ]]; then
  [[ -f zidren.toml && -f Cargo.toml && -f api/index.rs && -f vercel.json && ! -e public ]] || {
    echo "::error::Custom backend requires Zidren sources, Cargo.toml, api/index.rs, vercel.json and an unused public/ output directory."
    exit 1
  }
  kind=custom
elif [[ -f zidren.toml ]]; then
  kind=source
elif [[ -f Cargo.toml && -f api/index.rs && -d public && -f vercel.json ]]; then
  kind=export
else
  echo "::error::Check out a Zidren app or a standalone Rust Vercel export at the repository root."
  exit 1
fi

# Pages, styles and route rules are repackaged on every deploy. Keep all
# other tracked inputs (including build scripts and lockfiles) in the key.
exclude=(':(exclude)vercel.json' ':(exclude)public/**' ':(exclude)static/**' ':(exclude)zidren-templates.json' ':(exclude)zidren-pages.json')
if [[ "$kind" != export ]]; then
  exclude+=(':(exclude,glob)app/**/*.zidren' ':(exclude,glob)app/**/*.css' ':(exclude,glob)app/**/*.md' ':(exclude,glob)app/**/*.html')
fi
key=$(git ls-files -s -z -- . "${exclude[@]}" | sha256sum | cut -d' ' -f1)
echo "kind=$kind" >> "$GITHUB_OUTPUT"
echo "key=$kind-$key" >> "$GITHUB_OUTPUT"
