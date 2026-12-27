---
name: hackbricks-release
description: Prepare and validate a HackBricks version bump and GitHub release. Use when changing plugin/workshop versions, release tags, or publishing packages.
---

# HackBricks release checklist

1. Run `scripts/bump.sh X.Y.Z` to update `plugin.template.json`, `Cargo.toml`, and `solidcraft-workshop.json`, then regenerate `plugin.json`. With no argument, the script increments the current patch version.
2. Check `min_host_version` in `plugin.template.json`, `min_app_version` in `solidcraft-workshop.json`, the SolidCraft requirement in `README.md`, and `SOLIDCRAFT_VERSION` in `.github/workflows/ci.yml`. Run `python3 scripts/check_versions.py`.
3. Run `python3 scripts/generate_plugin_json.py --check`, `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets`, and `scripts/build.sh`.
4. Run `solidcraft-cli plugin check dist/hackbricks` and `solidcraft-cli plugin test dist/hackbricks --require-cases`.
5. Review the generated manifest and package. Commit the version change, then tag it as `vX.Y.Z`: `git tag -a vX.Y.Z -m "HackBricks X.Y.Z"`.
6. Push the commit and tag. CI verifies the tag, plugin version, repository URL, and package before creating the GitHub release.

Do not create or push a release tag until version checks and package tests pass.
