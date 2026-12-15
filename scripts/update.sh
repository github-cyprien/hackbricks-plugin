#!/usr/bin/env sh
# Builds, checks, tests and installs (or updates) the plugin in SolidCraft in one step.
# The install replaces an older package with the same id and takes effect without a restart.
set -eu
cd "$(dirname "$0")/.."

cli=${SOLIDCRAFT_CLI:-solidcraft-cli}
if ! command -v "$cli" >/dev/null 2>&1; then
  echo "solidcraft-cli not found; set SOLIDCRAFT_CLI=/path/to/solidcraft-cli" >&2
  exit 1
fi
if ! command -v jq >/dev/null 2>&1; then
  echo "jq is needed to review and install the package" >&2
  exit 1
fi

id=$(sed -n 's/^  "id": *"\([^"]*\)".*/\1/p' plugin.json)
if [ -z "$id" ]; then
  echo 'plugin.json has no "id" line' >&2
  exit 1
fi

echo "== Build"
scripts/build.sh

echo "== Check"
"$cli" plugin check "dist/$id"

echo "== Test"
"$cli" plugin test "dist/$id" --require-cases

zip="$(pwd)/dist/$id.zip"
echo "== Review install"
review=$("$cli" --keep-plugin-approvals exec plugin.install "$(jq -nc --arg path "$zip" '{path:$path,dry_run:true}')")
approval=$(printf '%s' "$review" | jq -r .approval)
archive=$(printf '%s' "$review" | jq -r .archive)
replaces=$(printf '%s' "$review" | jq -r '.replaces // empty')
if [ -n "$replaces" ]; then
  replace=true
  echo "  replaces $replaces"
else
  replace=false
  echo "  new install"
fi

echo "== Install"
params=$(jq -nc \
  --arg path "$zip" \
  --arg approval "$approval" \
  --arg archive "$archive" \
  --argjson replace "$replace" \
  '{path:$path, approval:$approval, archive:$archive, replace:$replace}')
installed=$(
  "$cli" --keep-plugin-approvals exec plugin.install "$params"
)
printf '%s' "$installed" | jq '{id, name, version, folder, installed, replaces}'

echo "== Done: $id installed from $zip (no restart needed)"
