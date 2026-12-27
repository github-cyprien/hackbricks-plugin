#!/usr/bin/env sh
# Rebuilds and reinstalls the plugin whenever its sources change.
# Defaults to fast mode (--dev --no-test) for quick iteration in SolidCraft.
# Pass --full to run the release build and all integration tests on each change.
# Needs inotify-tools (inotifywait). Stop with Ctrl+C.
set -eu
cd "$(dirname "$0")/.."

update_args="--fast"
for arg in "$@"; do
  case "$arg" in
    --full)
      update_args=""
      ;;
    --dev|--no-test|--fast)
      update_args="$arg"
      ;;
    -h|--help)
      echo "Usage: scripts/watch.sh [--fast | --dev | --no-test | --full]"
      exit 0
      ;;
    *)
      echo "Unknown option: $arg" >&2
      echo "Usage: scripts/watch.sh [--fast | --dev | --no-test | --full]" >&2
      exit 1
      ;;
  esac
done

if ! command -v inotifywait >/dev/null 2>&1; then
  echo "inotifywait is needed (install inotify-tools)" >&2
  exit 1
fi

paths="src tests wit plugin.json"
if [ -d assets ]; then paths="$paths assets"; fi
exclude='(\.sw[px]$|~$|/\.#|^\.#|/4913$|\.tmp$)'

run_update() {
  # shellcheck disable=SC2086
  scripts/update.sh $update_args
}

echo "== First update (${update_args:-full})"
run_update

echo
echo "Watching $paths ... (Ctrl+C to stop)"
while inotifywait -q -r -e close_write,create,delete,move --exclude "$exclude" $paths >/dev/null; do
  # Debounce bursts of editor events (e.g. save-all, atomic rename, format-on-save).
  while inotifywait -q -r -t 1 -e close_write,create,delete,move --exclude "$exclude" $paths >/dev/null; do
    :
  done
  echo
  echo "== Change detected"
  run_update || echo "Update failed; waiting for the next change" >&2
done
