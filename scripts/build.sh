#!/usr/bin/env sh
# Builds the plugin into dist/hackbricks/ (the package folder) and dist/hackbricks.zip
# (the file you install and release). The id comes from plugin.json.
# Options:
#   --dev   Build with the fast dev-wasm profile (no LTO, no strip) for local iteration.
set -eu
cd "$(dirname "$0")/.."

profile="release"
for arg in "$@"; do
  case "$arg" in
    --dev)
      profile="dev-wasm"
      ;;
    -h|--help)
      echo "Usage: scripts/build.sh [--dev]"
      exit 0
      ;;
    *)
      echo "Unknown option: $arg" >&2
      echo "Usage: scripts/build.sh [--dev]" >&2
      exit 1
      ;;
  esac
done

if command -v jq >/dev/null 2>&1; then
  id=$(jq -r '.id // empty' plugin.json)
else
  id=$(sed -n 's/^  "id": *"\([^"]*\)".*/\1/p' plugin.json)
fi
if [ -z "$id" ]; then
  echo 'plugin.json has no "id" line' >&2
  exit 1
fi

if [ "$profile" = "release" ]; then
  cargo build --release --target wasm32-unknown-unknown
else
  cargo build --profile "$profile" --target wasm32-unknown-unknown
fi
rm -rf "dist/$id" "dist/$id.zip"
mkdir -p "dist/$id"
wasm-tools component new "target/wasm32-unknown-unknown/$profile/plugin.wasm" -o "dist/$id/$id.wasm"
cp plugin.json "dist/$id/"
cp -R tests "dist/$id/"
if [ -d assets ]; then cp -R assets "dist/$id/"; fi
(cd "dist/$id" && zip -qr "../$id.zip" . -x 'tests/*')

if [ -n "${GITHUB_ENV:-}" ]; then echo "PLUGIN_ID=$id" >> "$GITHUB_ENV"; fi
echo "Built dist/$id/ and dist/$id.zip (profile: $profile)"
