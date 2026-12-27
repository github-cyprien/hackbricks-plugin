---
name: solidcraft-plugin-api
description: Work with the SolidCraft command plugin API, declared capabilities, WIT bindings, or dialog update protocol in this repository.
---

# SolidCraft plugin API in HackBricks

Read `wit/` for the authoritative host interface and `plugin.template.json` for the manifest source. The generated `plugin.json` declares `commands@0.2` and `dialog@0.1`; keep runtime command declarations and permissions aligned with host operations used by Rust.

## Command calls

The Rust entry point parses JSON parameters, invokes host commands through generated bindings, and returns JSON text. Check the WIT declaration before changing command arguments or result parsing. Solid operations use explicit bases, axes, lengths, radii, and operations. `axis` is a three-number direction vector. `solid.combine` supports operations such as `cut`, `join`, and `intersect`; prefer the shared helpers. Name generated timeline sketches with `unique_feature_name()`.

## Dialog updates

`DialogGuest::update_fields` returns a JSON object of patches keyed by field name. Each patch has a `value` member, for example `{ "length": { "value": 4 } }`. Return only fields that should change, and keep selector-dependent visibility, defaults, remembered values, and fixed-entry variants synchronized with the manifest.

When adding a host command, update runtime declarations in `plugin.template.json`, regenerate the manifest, then run `python3 scripts/generate_plugin_json.py --check`, `scripts/build.sh`, and `solidcraft-cli plugin check dist/hackbricks`.
