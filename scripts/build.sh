#!/usr/bin/env sh
# Builds the plugin into dist/hackbricks/ (the package folder) and dist/hackbricks.zip
# (the file you install and release). The id comes from plugin.json.
set -eu
cd "$(dirname "$0")/.."

id=$(sed -n 's/^  "id": *"\([^"]*\)".*/\1/p' plugin.json)
if [ -z "$id" ]; then
  echo 'plugin.json has no "id" line' >&2
  exit 1
fi

cargo build --release --target wasm32-unknown-unknown
rm -rf "dist/$id" "dist/$id.zip"
mkdir -p "dist/$id"
wasm-tools component new target/wasm32-unknown-unknown/release/plugin.wasm -o "dist/$id/$id.wasm"
cp plugin.json "dist/$id/"
cp -R tests "dist/$id/"
if [ -d assets ]; then cp -R assets "dist/$id/"; fi
(cd "dist/$id" && zip -qr "../$id.zip" . -x 'tests/*')

if [ -n "${GITHUB_ENV:-}" ]; then echo "PLUGIN_ID=$id" >> "$GITHUB_ENV"; fi
echo "Built dist/$id/ and dist/$id.zip"
