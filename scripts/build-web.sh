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
TARGET_DIR="${CARGO_TARGET_DIR:-target}"
cp "$TARGET_DIR/$TARGET/release/voxel-game.wasm" web/voxel-game.wasm

MINIQUAD_VERSION="$(grep -A1 '^name = "miniquad"' Cargo.lock | grep '^version' | head -1 | cut -d'"' -f2)"
if [ -z "$MINIQUAD_VERSION" ]; then
  echo "Error: could not find miniquad version in Cargo.lock" >&2
  exit 1
fi

GL_JS="$(ls -d ~/.cargo/registry/src/*/miniquad-${MINIQUAD_VERSION}/js/gl.js 2>/dev/null | head -1 || true)"
if [ -z "$GL_JS" ] || [ ! -f "$GL_JS" ]; then
  echo "Error: miniquad-${MINIQUAD_VERSION}/js/gl.js not found in ~/.cargo/registry/src/*/" >&2
  echo "Run 'cargo fetch' (or a build) first so the miniquad crate source is downloaded." >&2
  exit 1
fi
cp "$GL_JS" web/mq_js_bundle.js

SIZE="$(stat -c%s web/voxel-game.wasm)"
echo "Built web/voxel-game.wasm ($SIZE bytes)"
echo "Serve with: python3 scripts/serve-web.py"
echo "Then open http://127.0.0.1:8000"
