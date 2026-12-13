#!/usr/bin/env sh
# Bumps the plugin's patch version in plugin.json and in the dialog title, so both always agree.
# Usage: scripts/bump.sh [0.4.2]   (no argument: the next patch after the current version)
set -eu
cd "$(dirname "$0")/.."

current=$(jq -r .version plugin.json)
new=${1:-}
if [ -z "$new" ]; then
  major=$(printf '%s' "$current" | cut -d. -f1)
  minor=$(printf '%s' "$current" | cut -d. -f2)
  patch=$(printf '%s' "$current" | cut -d. -f3)
  new="$major.$minor.$((patch + 1))"
fi

tmp=$(mktemp)
jq --arg v "$new" '
  .version = $v
  | .runtime.entries |= map(
      if ((.input_schema.title? // "") | test("^HackBricks.* [0-9]+\\.[0-9]+\\.[0-9]+$")) then
        .input_schema.title |= sub("[0-9]+\\.[0-9]+\\.[0-9]+$"; $v)
      else . end
    )
' plugin.json > "$tmp"
mv "$tmp" plugin.json

echo "Version: $current -> $new"
echo "Next: git tag -a v$new -m \"HackBricks $new\" && git push origin v$new"
