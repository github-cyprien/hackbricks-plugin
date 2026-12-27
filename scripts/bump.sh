#!/usr/bin/env sh
# Bumps the plugin version in its source manifest, Cargo package and workshop listing.
# Usage: scripts/bump.sh [0.4.2]   (no argument: the next patch after the current version)
set -eu
cd "$(dirname "$0")/.."

if ! command -v jq >/dev/null 2>&1; then
  echo "jq is required to update the plugin manifests" >&2
  exit 1
fi

current=$(jq -er '.version | select(type == "string")' plugin.template.json)
new=${1:-}
if [ -z "$new" ]; then
  major=$(printf '%s' "$current" | cut -d. -f1)
  minor=$(printf '%s' "$current" | cut -d. -f2)
  patch=$(printf '%s' "$current" | cut -d. -f3)
  new="$major.$minor.$((patch + 1))"
fi
if ! printf '%s\n' "$new" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$'; then
  echo "Version must use MAJOR.MINOR.PATCH: $new" >&2
  exit 1
fi

manifest_tmp=$(mktemp)
workshop_tmp=$(mktemp)
cargo_tmp=$(mktemp)
trap 'rm -f "$manifest_tmp" "$workshop_tmp" "$cargo_tmp"' EXIT HUP INT TERM
jq --arg version "$new" '.version = $version' plugin.template.json > "$manifest_tmp"
jq --arg version "$new" '.version = $version' solidcraft-workshop.json > "$workshop_tmp"
python3 - "$new" Cargo.toml "$cargo_tmp" <<'PY'
import re
import sys

version, source, destination = sys.argv[1:]
text = open(source, encoding="utf-8").read()
updated, count = re.subn(
    r'(?m)^version = "[^"\n]+"$', f'version = "{version}"', text, count=1
)
if count != 1:
    raise SystemExit("Cargo.toml must contain one package version line")
open(destination, "w", encoding="utf-8").write(updated)
PY
mv "$manifest_tmp" plugin.template.json
mv "$workshop_tmp" solidcraft-workshop.json
mv "$cargo_tmp" Cargo.toml
python3 scripts/generate_plugin_json.py

printf 'Version: %s -> %s\n' "$current" "$new"
printf 'Next: git tag -a v%s -m "HackBricks %s" && git push origin v%s\n' "$new" "$new" "$new"
