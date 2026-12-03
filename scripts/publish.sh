#!/usr/bin/env bash
# Publish Rufast crates to crates.io in dependency order.
# Requires CARGO_REGISTRY_TOKEN (or a prior `cargo login`).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ -z "${CARGO_REGISTRY_TOKEN:-}" ]]; then
  echo "CARGO_REGISTRY_TOKEN is not set. Run 'cargo login' first." >&2
  exit 1
fi

for crate in rufast-core rufast-compiler rufast-server rufast-desktop rufast-cli; do
  echo "==> Publishing ${crate}"
  cargo publish --registry crates-io -p "${crate}"
  sleep 30
done

echo "All crates published."