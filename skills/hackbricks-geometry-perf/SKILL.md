---
name: hackbricks-geometry-perf
description: Design or optimize HackBricks CAD geometry and SolidCraft command sequences, including booleans, patterns, sketches, previews, or inspection calls.
---

# HackBricks geometry and performance

Inspect the builder and its fixtures first. Preserve physical dimensions, body names, reply JSON, and placement unless the task explicitly changes them.

- Prefer `solid.pattern.rectangular` for repeated cells and bricks; use the shared `pattern` helper where it fits.
- Group cutters into one `cut()` and solids into one `join()` when supported. Reuse shared `cut`, `join`, and `intersect` helpers.
- Avoid coincident solids in a join. Use a small deliberate overlap only when needed to prevent seams or disconnected geometry.
- Keep preview dimensions consistent with final geometry while omitting costly details such as holes, chamfers, threads, and excess polyline samples when suitable.
- Reuse the axis-parameterized `hole()` helper for standard hourglass holes.
- Use `unique_feature_name()` for timeline sketch names that could collide during repeated previews.
- Minimize `document.inspect`; request only the fields needed and avoid redundant body or timeline scans.

Add Rust unit tests for deterministic geometry and SolidCraft JSON fixtures for observable command results. For shape changes, compare bounds and volume; a successful build alone does not establish geometric correctness. Run `cargo fmt --check`, `cargo test`, `scripts/build.sh`, and the CLI plugin check/test suite when available.
