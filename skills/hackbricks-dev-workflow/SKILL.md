---
name: hackbricks-dev-workflow
description: Build, test, watch, or hot-install this HackBricks plugin. Use for local commands, fixture changes, or troubleshooting the WASM package workflow.
---

# Development workflow

## Prerequisites

Use the Rust toolchain and `wasm32-unknown-unknown` target declared by `rust-toolchain.toml`, plus `wasm-tools`, `jq`, `zip`, Python 3, and `solidcraft-cli`. Linux watching also needs `inotify-tools`.

## Commands

- Fast rebuild and install: `scripts/update.sh --fast`.
- Full build, CLI validation, fixture tests, and install: `scripts/update.sh`.
- Watch for edits and run fast updates: `scripts/watch.sh`; use `scripts/watch.sh --full` for full checks.
- Package only: `scripts/build.sh`; use `scripts/build.sh --dev` for the fast WASM profile.
- Rust checks: `cargo fmt --check`, `cargo test`, and `cargo clippy --all-targets`.
- Package checks: `solidcraft-cli plugin check dist/hackbricks` and `solidcraft-cli plugin test dist/hackbricks --require-cases`.
- After editing the manifest source, run `python3 scripts/generate_plugin_json.py`; CI checks freshness with `--check`.

Set `SOLIDCRAFT_CLI=/path/to/solidcraft-cli` if the executable is not on `PATH`.

## JSON fixtures

Each `tests/*.json` file is one CLI test case. Use representative entry parameters and assert relevant reply data in `expect`: names, `size`, `volume_mm3`, `bbox`, offset, or a specific error. Use tolerances for floating point volume and bounds. Include invalid-range or invalid-variant cases when relevant. Builds copy fixtures for CLI tests; `scripts/build.sh` excludes `tests/` from the distributable zip.
