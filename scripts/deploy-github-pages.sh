#!/usr/bin/env bash
set -euo pipefail

# Build the wasm bundle and publish web/ to the gh-pages branch.
# Usage: bash scripts/deploy-github-pages.sh [remote-url-or-name]
# Default remote: origin. Prints the public URL when done.

cd "$(dirname "$0")/.."

REMOTE="${1:-origin}"
if git remote get-url "$REMOTE" >/dev/null 2>&1; then
  REMOTE_URL="$(git remote get-url "$REMOTE")"
else
  REMOTE_URL="$REMOTE"
fi

bash scripts/build-web.sh

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

if git clone --quiet --depth 1 --branch gh-pages "$REMOTE_URL" "$TMP/site" 2>/dev/null; then
  cd "$TMP/site"
else
  mkdir -p "$TMP/site"
  cd "$TMP/site"
  git init --quiet -b gh-pages
  git remote add origin "$REMOTE_URL"
fi

# Replace stale build artifacts; keep any other files (CNAME etc).
rm -f index.html mq_js_bundle.js voxel-game.wasm
cp "$OLDPWD/web/index.html" "$OLDPWD/web/mq_js_bundle.js" "$OLDPWD/web/voxel-game.wasm" .
touch .nojekyll

git add -A
if git diff --cached --quiet; then
  echo "gh-pages already up to date"
else
  git -c user.name="$(git -C "$OLDPWD" config user.name)" \
      -c user.email="$(git -C "$OLDPWD" config user.email)" \
      commit --quiet -m "Deploy web build"
  git push --quiet origin gh-pages
  echo "Pushed gh-pages"
fi

REPO_PATH="$(printf '%s' "$REMOTE_URL" | sed -E 's#^(https://|git@)github.com[:/]##; s#\.git$##')"
OWNER="${REPO_PATH%%/*}"
REPO="${REPO_PATH##*/}"
echo "https://${OWNER}.github.io/${REPO}/"
