# HackBricks

HackBricks is a SolidCraft plugin for creating customizable parts compatible with the HackBricks
building system. Its parts are designed to be easy to 3D print, making HackBricks useful for quickly
prototyping electronic assemblies. Create brick shapes, mounts for electronic boards, and small
hardware directly in your SolidCraft document.

![HackBricks parts created in SolidCraft](assets/screenshots/hackbricks-overview.png)

## Features

- **Brick parts:** Cube (C), flat L (LF), upright L (L), Twist (T), Twist Corner (TC), brick mount
  (M), upright S, and upright U.
- **Electronic board mounts:** Presets for popular boards, including the ESP32 DevKit, RC-522 RFID
  reader, Arduino Nano, Raspberry Pi Pico, LOLIN D1 mini, NodeMCU ESP8266, and a single button.
- **Hardware:** Create screws with an optional smooth shank (2.5 mm straight after the 1.5 mm head cone, then 4 mm steps), nuts, clips, and lockers.
  Clip A, Clip, and M4 clip support length compensation that extends the overall X length by
  0.1 mm per length step above 2.
- **Gears:** Create native module-1 spur gears with 16, 32, 48, or 64 teeth, alone or in a pair.
  Gears are 4 mm thick, with 8 mm-spaced HackBricks mounting holes on single gears. A pair is
  fused into one body. The native tooth profile is a printable polygonal involute approximation.
- **Motor parts:** Create the fixed 3-5-3 SG90 inside plate with its U-shaped cradle and pierced rear
  reinforcement. Place three bricks on each side, three at the front, or all around the support
  (five at the front and three on each side). The SG90 servo shaft option creates a three-hole brick with a square
  middle cell containing the exact `sg90_center` geometry.
- **Spring:** Create a flexible sinusoidal section between two rows of standard HackBricks. Set the
  number of end cubes and the spring length in 8 mm modules. The spring follows a 7.2 mm wave and
  is 4 mm thick.
- **Covers:** Choose a box (CPC), flat cover plate (CP), vertical corner plate (CPV), or raised-edge
  cover (CPW), each with an image preview. Length and width are set in 8 mm modules; wall thickness
  is in millimetres. The box also has a configurable height in 8 mm modules.
- **Custom dimensions:** Adjust part sizes and settings in the plugin dialog.
- **Remembered settings:** Reuse the last settings for each part family or hardware type.
- **Convenient placement:** Place generated parts beside existing bodies or at the origin.

Requires SolidCraft 0.64.0 or later.

## Development

The build scripts require Rust with the `wasm32-unknown-unknown` target and `wasm-tools`.
`scripts/build.sh` creates an installable package under `dist/`; use `scripts/build.sh --dev`
for a faster local build. The Linux update and watch scripts require `jq`; `watch.sh` also uses
`inotify-tools`. The full SolidCraft CLI check and geometry cases are run in CI.

```sh
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
scripts/build.sh --dev
```

## Installation

1. [Download and install SolidCraft](https://solidcraft.io/download/).
2. In SolidCraft, open **Preferences → Plugins** and choose **Install from URL…**.
3. Enter `https://github.com/github-cyprien/hackbricks-plugin` and choose **Review package**.
4. Review the plugin details and permissions, then choose **Install**.

