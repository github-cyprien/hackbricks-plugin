#!/usr/bin/env sh
# Bumps the plugin version in plugin.json and solidcraft-workshop.json.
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
trap 'rm -f "$tmp"' EXIT HUP INT TERM
jq --arg v "$new" '.version = $v' plugin.json > "$tmp"
mv "$tmp" plugin.json
jq --arg v "$new" '.version = $v' solidcraft-workshop.json > "$tmp"
mv "$tmp" solidcraft-workshop.json
sed "s/^version = \"[0-9.]*\"$/version = \"$new\"/" Cargo.toml > "$tmp"
mv "$tmp" Cargo.toml
sed "/^name = \"hackbricks-plugin\"$/ { n; s/^version = \"[0-9.]*\"$/version = \"$new\"/; }" Cargo.lock > "$tmp"
mv "$tmp" Cargo.lock

echo "Version: $current -> $new"
echo "Next: git tag -a v$new -m \"HackBricks $new\" && git push origin v$new"
