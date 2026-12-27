---
name: hackbricks-new-part
description: Add or change a HackBricks part, hardware item, command entry, or its dialog. Use when editing plugin inputs, generated body naming, previews, remembered settings, or geometry fixtures.
---

# HackBricks part workflow

Trace the entry from `plugin.template.json` through `route_entry`, the builder, naming, dialog settings, and `tests/*.json` before editing. Keep each surface synchronized:

- Edit the command schema in `plugin.template.json`, then run `python3 scripts/generate_plugin_json.py`. Keep descriptions specific and retain correct defaults and conditional visibility.
- Update typed entry routing and builder dispatch in `src/lib.rs`.
- Update `selector_field`, `setting_kind`, `remembered_params`, `initial_dialog_values`, and `DialogGuest::update_fields` when fields or remembered settings change.
- Add a typed `BodyName` case and cover its public name in the Rust naming unit test.
- Keep preview dimensions and placement consistent with final geometry while omitting expensive detail when practical.
- Add or update SolidCraft fixtures under `tests/`. Cover reply fields, body/component names, bounds or volume when stable, and invalid input where relevant.

## Physical conventions

- Standard brick pitch: 8 mm; brick height: 4 mm.
- Standard outer chamfer: 0.2 mm.
- Standard hourglass hole: 3.4 mm end radius and 2.6 mm waist radius.
- Shared screw thread: `Custom Tr5.3x1.25`.

Do not silently change established body names, dimensions, or reply shapes. Validate with `cargo fmt --check`, `cargo test`, `python3 scripts/generate_plugin_json.py --check`, `scripts/build.sh`, and `solidcraft-cli plugin check/test dist/hackbricks --require-cases` when the CLI is available.
