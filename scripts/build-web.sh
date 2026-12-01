#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

TARGET="wasm32-unknown-unknown"

if ! rustup target list --installed | grep -qx "$TARGET"; then
  echo "Error: target '$TARGET' is not installed." >&2
  echo "Fix: rustup target add wasm32-unknown-unknown" >&2
  exit 1
fi

cargo build --release --target "$TARGET"

mkdir -p web
cp "target/$TARGET/release/voxel-game.wasm" web/voxel-game.wasm

BUNDLE="$(ls -d ~/.cargo/registry/src/*/macroquad-0.4.16/js/mq_js_bundle.js 2>/dev/null | head -1 || true)"
if [ ! -f web/mq_js_bundle.js ] && [ -n "$BUNDLE" ]; then
  cp "$BUNDLE" web/mq_js_bundle.js
fi

SIZE="$(stat -c%s web/voxel-game.wasm)"
echo "Built web/voxel-game.wasm ($SIZE bytes)"
echo "Serve with: python3 scripts/serve-web.py"
echo "Then open http://127.0.0.1:8000"
