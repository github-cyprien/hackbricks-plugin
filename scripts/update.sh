#!/usr/bin/env sh
# Builds, checks, tests and installs (or updates) the plugin in SolidCraft in one step.
# The install replaces an older package with the same id and takes effect without a restart.
# Options:
#   --dev       Build with the fast dev-wasm profile (no LTO, no strip).
#   --no-test   Skip solidcraft-cli plugin test for faster iteration.
#   --fast      Shorthand for --dev --no-test.
set -eu
cd "$(dirname "$0")/.."

build_args=""
run_tests=true
for arg in "$@"; do
  case "$arg" in
    --dev)
      build_args="--dev"
      ;;
    --no-test)
      run_tests=false
      ;;
    --fast)
      build_args="--dev"
      run_tests=false
      ;;
    -h|--help)
      echo "Usage: scripts/update.sh [--dev] [--no-test] [--fast]"
      exit 0
      ;;
    *)
      echo "Unknown option: $arg" >&2
      echo "Usage: scripts/update.sh [--dev] [--no-test] [--fast]" >&2
      exit 1
      ;;
  esac
done

cli=${SOLIDCRAFT_CLI:-solidcraft-cli}
if ! command -v "$cli" >/dev/null 2>&1; then
  echo "solidcraft-cli not found; set SOLIDCRAFT_CLI=/path/to/solidcraft-cli" >&2
  exit 1
fi
if ! command -v jq >/dev/null 2>&1; then
  echo "jq is needed to review and install the package" >&2
  exit 1
fi

id=$(jq -r '.id // empty' plugin.json)
if [ -z "$id" ]; then
  echo 'plugin.json has no "id" line' >&2
  exit 1
fi

echo "== Build"
# shellcheck disable=SC2086
scripts/build.sh $build_args

echo "== Check"
"$cli" plugin check "dist/$id"

if [ "$run_tests" = true ]; then
  echo "== Test"
  "$cli" plugin test "dist/$id" --require-cases
else
  echo "== Test (skipped)"
fi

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
