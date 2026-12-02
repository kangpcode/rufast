#!/usr/bin/env bash
# Rufast libs bootstrap
# Usage: ./scripts/bootstrap.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "Rufast libs bootstrap"
echo "Rust: cargo vendor libs/crates"
if command -v cargo >/dev/null 2>&1; then
  cargo vendor libs/crates || true
fi

echo "JS: pnpm install (store-dir from .npmrc)"
if command -v pnpm >/dev/null 2>&1; then
  pnpm install --store-dir ./libs/js || true
fi

echo "Dart: set PUB_CACHE=libs/dart"
export PUB_CACHE="$ROOT/libs/dart"
echo "Done. Run 'flutter pub get' in mobile/ with PUB_CACHE set."
