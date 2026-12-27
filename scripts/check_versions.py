#!/usr/bin/env python3
"""Check that plugin, Cargo, workshop and host requirement versions agree."""

import json
from pathlib import Path
import re
import tomllib

ROOT = Path(__file__).resolve().parent.parent
plugin = json.loads((ROOT / "plugin.json").read_text(encoding="utf-8"))
workshop = json.loads((ROOT / "solidcraft-workshop.json").read_text(encoding="utf-8"))
with (ROOT / "Cargo.toml").open("rb") as source:
    cargo = tomllib.load(source)
workflow = (ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
readme = (ROOT / "README.md").read_text(encoding="utf-8")

errors = []
plugin_version = plugin.get("version")
for label, version in (
    ("solidcraft-workshop.json", workshop.get("version")),
    ("Cargo.toml", cargo.get("package", {}).get("version")),
):
    if version != plugin_version:
        errors.append(f"{label} version {version!r} does not match plugin.json {plugin_version!r}")

host_version = plugin.get("min_host_version")
if workshop.get("min_app_version") != host_version:
    errors.append("solidcraft-workshop.json min_app_version does not match plugin.json min_host_version")
cli_version = re.search(r'^  SOLIDCRAFT_VERSION: "([^"]+)"$', workflow, re.MULTILINE)
if cli_version is None or cli_version.group(1) != host_version:
    errors.append("CI SOLIDCRAFT_VERSION does not match plugin.json min_host_version")
readme_version = re.search(r"^Requires SolidCraft ([0-9]+\.[0-9]+)(?:\.0)? or later\.$", readme, re.MULTILINE)
if readme_version is None or f"{readme_version.group(1)}.0" != host_version:
    errors.append("README SolidCraft requirement does not match plugin.json min_host_version")

if errors:
    raise SystemExit("Version consistency check failed:\n- " + "\n- ".join(errors))
print(f"Plugin {plugin_version}; SolidCraft minimum {host_version}: versions agree")
