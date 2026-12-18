#!/usr/bin/env bash
set -euo pipefail

if [[ "$TOKEN_SET" != true || "$TEAM_SET" != true || "$PROJECT_SET" != true ]]; then
  echo "::error::Set VERCEL_TOKEN, VERCEL_ORG_ID and VERCEL_PROJECT_ID in GitHub Secrets."
  exit 1
fi
[[ "$TARGET" == preview || "$TARGET" == production ]] || { echo "::error::Invalid target"; exit 1; }
[[ "$CLI_VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "::error::Use an exact Zidren version"; exit 1; }
[[ "$RUNNER_OS" == Linux && "$RUNNER_ARCH" == X64 ]] || { echo "::error::Use a Linux x64 runner"; exit 1; }

if [[ -f zidren.toml ]]; then
  echo "kind=source" >> "$GITHUB_OUTPUT"
elif [[ -f Cargo.toml && -f api/index.rs && -d public && -f vercel.json ]]; then
  # The export contract reserves public/ for static files only.
  key=$(git ls-files -s -z -- . ':(exclude)public/**' | sha256sum | cut -d' ' -f1)
  if [[ -f public/404.html ]]; then key="$key-404"; fi
  echo "kind=export" >> "$GITHUB_OUTPUT"
  echo "key=$key" >> "$GITHUB_OUTPUT"
else
  echo "::error::Check out a Zidren app or a standalone Rust Vercel export at the repository root."
  exit 1
fi
