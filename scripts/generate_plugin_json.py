#!/usr/bin/env python3
"""Expand local schema references in plugin.template.json into the distributable plugin.json."""

import argparse
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent.parent
TEMPLATE = ROOT / "plugin.template.json"
OUTPUT = ROOT / "plugin.json"


def expand(value, definitions):
    if isinstance(value, dict):
        if set(value) == {"$ref"}:
            ref = value["$ref"]
            prefix = "#/$defs/"
            if not ref.startswith(prefix) or ref[len(prefix):] not in definitions:
                raise ValueError(f"unsupported or missing local reference: {ref}")
            return expand(definitions[ref[len(prefix):]], definitions)
        return {key: expand(item, definitions) for key, item in value.items()}
    if isinstance(value, list):
        return [expand(item, definitions) for item in value]
    return value


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail if plugin.json is stale")
    args = parser.parse_args()

    template = json.loads(TEMPLATE.read_text(encoding="utf-8"))
    definitions = template.pop("$defs", {})
    generated = json.dumps(expand(template, definitions), ensure_ascii=False, indent=2) + "\n"
    if args.check:
        if not OUTPUT.exists() or OUTPUT.read_text(encoding="utf-8") != generated:
            print("plugin.json is stale; run python3 scripts/generate_plugin_json.py", file=sys.stderr)
            return 1
    else:
        OUTPUT.write_text(generated, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
