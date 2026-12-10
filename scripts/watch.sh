#!/usr/bin/env sh
# Rebuilds, tests and reinstalls the plugin whenever its sources change.
# Needs inotify-tools (inotifywait). Stop with Ctrl+C.
set -eu
cd "$(dirname "$0")/.."

if ! command -v inotifywait >/dev/null 2>&1; then
  echo "inotifywait is needed (install inotify-tools)" >&2
  exit 1
fi

paths="src tests wit plugin.json"
if [ -d assets ]; then paths="$paths assets"; fi

echo "== First update"
scripts/update.sh

echo
echo "Watching $paths ... (Ctrl+C to stop)"
while inotifywait -q -r -e close_write,create,delete,move $paths >/dev/null; do
  echo
  echo "== Change detected"
  scripts/update.sh || echo "Update failed; waiting for the next change" >&2
done
