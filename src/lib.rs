//! HackBricks: generates HackBricks parts in the open design.
//!
//! The `part` entry makes a HackBrick part: eight families, chosen by `family`: C (a 3D grid), L and
//! LF (L shaped), S and U (three segments), T (a straight strip whose bricks alternate between
//! flat and stood on edge), TC (the same strip turned 90° in the plan, two arms sharing a
//! corner) and M (a breakout-board mount, from the board's length and width). Every cell is the standard HackBrick: an 8 x 8 x 4 mm block with an hourglass hole
//! through it (two cones meeting at a 2.6 mm waist) and 0.2 mm chamfers on its twelve outer edges.
//! Holes point up (Z), except the walls of L, S and U, whose bricks are turned 90° so their holes
//! point along Y, the stood-up bricks of T (turned about Y, holes along X) and the stood-up bricks
//! of the TC X arm (turned about X, holes along Y). L, S and U also have 8 x 4 x 4 mm junction
//! blocks with the same chamfers. Cells are one brick pitch apart (8 mm in X and Y); a part rests
//! on Z=0 (centred in X and Y), its bricks joined into one body, placed in its own component.
//!
//! The `attach` entry makes fasteners and parts that lock HackBricks together. The `clip` (clip-x)
//! is a 4 × length mm bar of three coaxial frusta along X, 3.2 mm thick, with a 2.0 → 3.2 mm
//! trapezoidal slot through it. The `locker` is a vertical peg, Ø 5.1 mm, tapering from 1.8 mm
//! wide at the bottom to 2.9 mm at the top; its reinforced version widens to 2.0–3.0 mm and adds
//! a notch in the top.
//!
//! Its fasteners are a countersunk slotted screw, an easy-head screw, a hex nut and an easy-head
//! nut. Screws and nuts share one modelled trapezoidal thread (Custom
//! Tr5.3x1.25) so they mate, with FDM clearance in the nut.

wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });

use craft::plugin::commands;
use craft::plugin::types::{FieldFailure, PluginError};
use exports::craft::plugin::dialog_provider::Guest as DialogGuest;
use exports::craft::plugin::entry::Guest;
use serde_json::{Value, json};

const BRICK_SIZE: f64 = 8.0;
const BRICK_HEIGHT: f64 = 4.0;
const CHAMFER_DISTANCE: f64 = 0.2;
const MAX_PER_SIDE: u32 = 30;
const REMEMBER_KEY_PREFIX: &str = "io.hackbricks.settings.";

// The locker: a vertical peg, Ø 5.1 mm, tapering from 1.8 mm wide at the bottom to 2.9 mm at the
// top; `length` units of 4 mm less the 1.8 mm base give its height. The strong version is wider
// (2.0 mm at the bottom, 3.0 mm at the top) and has a 1.5 x 1.5 x 0.6 mm notch cut into the top
// centre.
const LOCKER_RADIUS: f64 = 2.55;
const LOCKER_HALF_BOTTOM: f64 = 0.9;
const LOCKER_HALF_TOP: f64 = 1.45;
const LOCKER_STRONG_HALF_BOTTOM: f64 = 1.0;
const LOCKER_STRONG_HALF_TOP: f64 = 1.5;
const LOCKER_CUT_LENGTH: f64 = 20.0;
const LOCKER_CUT_WIDTH: f64 = 12.0;
const LOCKER_CUT_Z_PAD: f64 = 2.0;
const LOCKER_NOTCH: f64 = 1.5;
const LOCKER_NOTCH_DEPTH: f64 = 0.6;

// The breakout-board mount ("Brick mount"): a row of bricks along Y under the board, a solid
// flange along one long side, and a clamp at each end made of a small block and two thin
// triangular lips that leave a horizontal slot for the board. The two tab positions are computed
// from the board size: `x_shift` moves them along Y, `y_shift` along X.
const MOUNT_MARGIN: f64 = 0.4;
const MOUNT_CORNER: f64 = 3.6;
const MOUNT_GUARD: f64 = 2.0; // at least 1 mm each end
const MOUNT_LIP: f64 = 0.8;
const MOUNT_TICK_PITCH: f64 = 1.0;
const MOUNT_TICK_WIDTH_OFFSET: f64 = 2.0;
const MOUNT_TICK_WIDTH: f64 = 0.4;
const MOUNT_TICK_DEPTH: f64 = 0.4;
const MOUNT_TICK_HEIGHT: f64 = 2.4;

#[derive(Clone, Copy)]
enum GearHoles {
    Center,
    HackBricksPattern,
}

// The clips: three coaxial frusta along X, clipped to a thickness in Z, with a trapezoidal slot
// through Z that is narrow at the closed (-X) end and wider at the open (+X) end.
const CLIP_END: f64 = 2.2;
const CLIP_R1: f64 = 3.15;
const CLIP_R2: f64 = 2.5;
const CLIP_R3: f64 = 2.65;
const CLIP_SLOT_OFFSET: f64 = 1.6;
const CLIP_CUT_LENGTH: f64 = 100.0;

/// What sets the two clip variants apart: the body's thickness, the +X end's flare, and the slot.
#[derive(Clone, Copy)]
struct ClipSpec {
    thickness: f64,
    right_radius: f64,
    slot_bottom: f64,
    slot_top: f64,
}

/// clip-x: a wide slot in a thin 3.2 mm body, with a larger flare at the +X end.
const CLIP_X: ClipSpec = ClipSpec {
    thickness: 3.2,
    right_radius: 3.25,
    slot_bottom: 2.0,
    slot_top: 3.2,
};

/// clip-a: a narrow slot in a thicker 4.6 mm body, both ends 6.3 mm.
const CLIP_A: ClipSpec = ClipSpec {
    thickness: 4.6,
    right_radius: 3.15,
    slot_bottom: 0.8,
    slot_top: 1.2,
};

// The M4 cut of clip-m4: an Ø 3 → 3.6 mm hole along X, and a 5.8 mm countersink 3 mm deep at +X.
const M4_HOLE_RADIUS: f64 = 1.5;
const M4_HOLE_TOP: f64 = 1.8;
const M4_FRAISE_RADIUS: f64 = 1.8;
const M4_FRAISE_TOP: f64 = 2.9;
const M4_FRAISE_DEPTH: f64 = 3.0;

// The screws and nuts. The threads are modelled with SolidCraft's thread engine, the same custom
// trapezoidal thread on the screw and in the nut so they mate, with FDM clearance in the nut.
const SCREW_RADIUS: f64 = 2.65; // Ø 5.3 rod (the thread's major diameter)
const SMOOTH_SHANK_RADIUS: f64 = 2.5; // Ø 5 mm, clears the 5.2 mm minimum brick-hole diameter
const THREAD: &str = "Custom Tr5.3x1.25";
const THREAD_CLEARANCE_STRONG: f64 = 0.15;
const THREAD_CLEARANCE_EASY: f64 = 0.25;
const NUT_HOLE_RADIUS: f64 = 2.75; // Ø 5.5 hole before threading
const NUT_HEIGHT: f64 = 4.0;
const HEX_ACROSS_FLATS: f64 = 8.0;
const HEX_STOCK_RADIUS: f64 = 4.7; // a little over the hexagon's 8/√3 circumradius
const EASY_HUB_RADIUS: f64 = 4.1;
const EASY_LOBE_RADIUS: f64 = 1.5;
const EASY_LOBE_DISTANCE: f64 = 3.98;
const EASY_KNOB_HEIGHT: f64 = 4.0;
const SLOT_HEAD_LARGE: f64 = 3.4; // Ø 6.8 countersunk face
const SLOT_HEAD_SMALL: f64 = 2.6; // Ø 5.2 at the rod
const SLOT_HEAD_HEIGHT: f64 = 2.0;
const SLOT_WIDTH: f64 = 1.0;
const SLOT_LENGTH: f64 = 7.0;
const SLOT_DEPTH: f64 = 1.2;
const COLLAR_RADIUS: f64 = 3.4; // Ø 6.8 at the knob
const COLLAR_TOP: f64 = 2.6; // Ø 5.2 at the rod
const EASY_HEAD_HEIGHT: f64 = 5.5; // knob 4 + collar 2, overlapping 0.5
const SCREW_END: f64 = 4.0; // each length step adds 4 mm to the screw, including its head cone
const SCREW_HEAD_CONE: f64 = 1.5;
const SCREW_TIP: f64 = 0.5; // plain lead-in at the free end of the rod
const SCREW_THREAD_START_OVERLAP: f64 = 0.1; // overlap the head or smooth shank to avoid a visible neck
const FIRST_SMOOTH_SHANK_LENGTH: f64 = 2.5; // first 4 mm step includes the 1.5 mm head cone
const SCREW_TIP_RADIUS: f64 = 1.875; // Custom Tr5.3x1.25's minor radius (the thread root)
const SCREW_THREAD_PITCH: f64 = 1.25;
const MIN_SCREW_THREAD_LENGTH: f64 = 2.0 * SCREW_THREAD_PITCH;
const PREVIEW_SMOOTH_RADIUS_BONUS: f64 = 0.25;

const X: [f64; 3] = [1.0, 0.0, 0.0];
const Y: [f64; 3] = [0.0, 1.0, 0.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];

struct Plugin;

/// Where the top return of a vertical part is, or none for the L.
#[derive(Clone, Copy)]
enum Top {
    None,
    Far(u32),
    Near(u32),
}

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let mut params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let (operation, fixed_value) =
            route_entry(&entry).ok_or_else(|| invalid("entry", format!("no entry `{entry}`")))?;
        if let Some(value) = fixed_value {
            let field = if operation == "part" {
                "family"
            } else {
                "type"
            };
            params[field] = Value::String(value.to_owned());
        }
        let result = match operation {
            "part" => make_part(&params),
            "attach" => make_attach(&params),
            "gears" => make_gears(&params),
            "spring" => make_spring(&params),
            "motors" => make_motors(&params),
            "wheel" => make_wheel(&params),
            "cover" => make_cover(&params),
            _ => unreachable!("route_entry only returns known operations"),
        }?;
        if flag(&params, "remember", false)? && !is_preview()? {
            save_remembered(operation, &params)?;
        }
        Ok(result)
    }
}

fn route_entry(entry: &str) -> Option<(&'static str, Option<&'static str>)> {
    let route = match entry {
        "part" => ("part", None),
        "attach" => ("attach", None),
        "brick-c" => ("part", Some("C")),
        "brick-lf" => ("part", Some("LF")),
        "brick-l" => ("part", Some("L")),
        "brick-t" => ("part", Some("T")),
        "brick-tc" => ("part", Some("TC")),
        "brick-m" => ("part", Some("M")),
        "brick-s" => ("part", Some("S")),
        "brick-u" => ("part", Some("U")),
        "attach-screw-easy" => ("attach", Some("screw_easy")),
        "attach-nut-easy" => ("attach", Some("nut_easy")),
        "attach-screw-slot" => ("attach", Some("screw_slot")),
        "attach-nut-hex" => ("attach", Some("nut_hex")),
        "attach-clip-a" => ("attach", Some("clip_a")),
        "attach-clip" => ("attach", Some("clip")),
        "attach-locker" => ("attach", Some("locker")),
        "attach-clip-m4" => ("attach", Some("clip_m4")),
        "gears" => ("gears", None),
        "spring" => ("spring", None),
        "motors" => ("motors", None),
        "wheel" => ("wheel", None),
        "cover" => ("cover", None),
        _ => return None,
    };
    Some(route)
}

/// Builds a toothed wheel based on the supplied 32, 48 or 64 mm rim diameter.
fn make_wheel(params: &Value) -> Result<String, PluginError> {
    let size = wheel_size(params)?;
    let preview = is_preview()?;
    let root = unique_body_name("Wheel", &size.to_string())?;
    let rim_radius = size as f64 / 2.0;
    let tip_radius = rim_radius + 0.6;
    let inner_radius = rim_radius - 2.0;
    let sketch = format!("{root} profile");
    run("sketch.create", json!({"name": sketch, "plane": "XY"}))?;
    run(
        "sketch.line",
        json!({
            "sketch": sketch,
            "points": wheel_outline(rim_radius, tip_radius, preview),
            "closed": true
        }),
    )?;
    run(
        "sketch.circle.center",
        json!({
            "sketch": sketch, "center": [0.0, 0.0], "radius": inner_radius
        }),
    )?;
    run("sketch.finish", json!({}))?;
    run(
        "solid.extrude",
        json!({
            "sketch": sketch, "profiles": [{"point": [rim_radius - 1.0, 0.0]}],
            "distance": 6.0, "operation": "new_body", "body_name": root,
            "name": format!("Wheel {size} mm toothed rim")
        }),
    )?;
    run(
        "solid.extrude",
        json!({
            "sketch": sketch, "profiles": [{"point": [0.0, 0.0]}],
            "distance": 4.0, "operation": "join", "targets": [root],
            "name": "Wheel centre disk"
        }),
    )?;
    let offsets: &[f64] = match size {
        32 => &[8.0],
        48 => &[8.0, 16.0],
        _ => &[8.0, 16.0, 24.0],
    };
    let mut hole_positions = vec![(0.0, 0.0)];
    hole_positions.extend(
        offsets
            .iter()
            .flat_map(|d| [(*d, 0.0), (-*d, 0.0), (0.0, *d), (0.0, -*d)]),
    );
    for (x, y) in hole_positions {
        for (z, radius, top_radius) in [(0.0, 3.4, 2.6), (2.0, 2.6, 3.4)] {
            run(
                "solid.cone",
                json!({
                    "base": [x, y, z], "axis": "Z", "height": 2.0,
                    "radius": radius, "top_radius": top_radius,
                    "operation": "cut", "targets": [root]
                }),
            )?;
        }
    }
    settle_bodies(
        &[root.clone()],
        Settle {
            place: flag(params, "place_beside", true)?,
            align_y: false,
            ground_z: true,
        },
    )?;
    let made = reply("component.from_bodies", json!({"bodies": [root]}))?;
    if !made
        .get("components")
        .and_then(Value::as_array)
        .is_some_and(|items| !items.is_empty())
    {
        return Err(invalid(
            "component",
            "the wheel was not made into a component",
        ));
    }
    Ok(json!({"size_mm": size, "teeth": 16, "body": root}).to_string())
}

fn wheel_size(params: &Value) -> Result<u32, PluginError> {
    let size = match params.get("size") {
        None | Some(Value::Null) => 32,
        Some(Value::String(value)) => value
            .parse::<u32>()
            .map_err(|_| invalid("size", "must be 32, 48 or 64"))?,
        Some(Value::Number(value)) => value
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| invalid("size", "must be 32, 48 or 64"))?,
        Some(_) => return Err(invalid("size", "must be 32, 48 or 64")),
    };
    if ![32, 48, 64].contains(&size) {
        return Err(invalid("size", "must be 32, 48 or 64"));
    }
    Ok(size)
}

fn wheel_outline(rim_radius: f64, tip_radius: f64, preview: bool) -> Vec<[f64; 2]> {
    const TEETH: usize = 16;
    let pitch = std::f64::consts::TAU / TEETH as f64;
    let half_width: f64 = 0.4;
    let alpha = (half_width / rim_radius).asin();
    let mut points = Vec::with_capacity(TEETH * 12);
    for i in 0..TEETH {
        let theta = i as f64 * pitch;
        points.push([
            rim_radius * (theta - alpha).cos(),
            rim_radius * (theta - alpha).sin(),
        ]);
        let (sin_t, cos_t) = theta.sin_cos();
        let radial = [cos_t, sin_t];
        let tangent = [-sin_t, cos_t];
        for offset in [-half_width, half_width] {
            points.push([
                tip_radius * radial[0] + offset * tangent[0],
                tip_radius * radial[1] + offset * tangent[1],
            ]);
        }
        points.push([
            rim_radius * (theta + alpha).cos(),
            rim_radius * (theta + alpha).sin(),
        ]);
        let segments = if preview { 2 } else { 8 };
        for step in 1..segments {
            let a = theta + alpha + (pitch - 2.0 * alpha) * step as f64 / segments as f64;
            points.push([rim_radius * a.cos(), rim_radius * a.sin()]);
        }
    }
    points
}

/// Builds an upright HackBricks spring between two rows of standard bricks.
fn make_spring(params: &Value) -> Result<String, PluginError> {
    let before = count_range(params, "before", 2, 1, 30)?;
    let spring = count_range(params, "spring_length", 3, 1, 30)?;
    let after = count_range(params, "after", 2, 1, 30)?;
    let place = flag(params, "place_beside", true)?;
    let preview = is_preview()?;
    let total = before + spring + after;
    let centre_y = (total as f64 - 1.0) * BRICK_SIZE / 2.0;
    let description = format!("{before}-{spring}-{after}");
    let body = unique_body_name("Spring", &description)?;
    let before_body = body.clone();
    let after_body = format!("{body}__after");
    let wave_body = format!("{body}__flexure");

    let before_plan: Vec<(i64, i64)> = (0..before as i64).map(|y| (0, y)).collect();
    build_layer(&before_body, &before_plan, 0, [0.0, centre_y, 0.0], preview)?;
    let after_plan: Vec<(i64, i64)> = (before + spring..total).map(|y| (0, y as i64)).collect();
    build_layer(&after_body, &after_plan, 0, [0.0, centre_y, 0.0], preview)?;

    const AMPLITUDE: f64 = 3.6;
    const STRIP_WIDTH: f64 = 0.8;
    const ANCHOR_DEPTH: f64 = 1.5;
    let span = spring as f64 * BRICK_SIZE;
    let start_y = before as f64 * BRICK_SIZE - centre_y - BRICK_SIZE / 2.0;
    let path_span = span + 2.0 * ANCHOR_DEPTH;
    let samples = spring as usize * 64 + 24;
    let mut side_a = Vec::with_capacity(samples + 1);
    let mut side_b = Vec::with_capacity(samples + 1);
    for i in 0..=samples {
        let y = -ANCHOR_DEPTH + path_span * i as f64 / samples as f64;
        let angle = std::f64::consts::FRAC_PI_2 * y;
        let x = AMPLITUDE * angle.sin();
        let dx_dy = AMPLITUDE * std::f64::consts::FRAC_PI_2 * angle.cos();
        let norm = (1.0 + dx_dy * dx_dy).sqrt();
        let nx = 1.0 / norm;
        let ny = -dx_dy / norm;
        let r = STRIP_WIDTH / 2.0;
        side_a.push([x + nx * r, start_y + y + ny * r]);
        side_b.push([x - nx * r, start_y + y - ny * r]);
    }
    let mut outline = side_a;
    outline.extend(side_b.into_iter().rev());

    let sketch = unique_feature_name(&format!("{wave_body} profile"))?;
    run(
        "sketch.create",
        json!({
            "name": sketch,
            "plane": {
                "origin": [0.0, 0.0, -BRICK_HEIGHT / 2.0],
                "x_dir": [1.0, 0.0, 0.0],
                "y_dir": [0.0, 1.0, 0.0]
            }
        }),
    )?;
    run(
        "sketch.line",
        json!({"sketch": sketch, "points": outline, "closed": true}),
    )?;
    run("sketch.finish", json!({}))?;
    run(
        "solid.extrude",
        json!({
            "sketch": sketch,
            "profiles": [{"point": [0.0, start_y + span / 2.0]}],
            "distance": BRICK_HEIGHT,
            "direction": "positive",
            "body_name": wave_body,
            "name": format!("Create {wave_body}"),
        }),
    )?;
    join(&before_body, &[after_body.as_str(), wave_body.as_str()])?;
    let offset = into_component(
        &body,
        Settle {
            place,
            align_y: true,
            ground_z: true,
        },
    )?;
    Ok(json!({
        "family": "SP",
        "size": [before, spring, after],
        "bricks": before + after,
        "spring_length": spring,
        "preview": preview,
        "body": body,
        "component": body,
        "offset": offset,
    })
    .to_string())
}

/// Builds the fixed 3-5-3 SG90 inside plate and its selectable brick pattern.
fn make_motors(params: &Value) -> Result<String, PluginError> {
    let motor = params
        .get("motor")
        .and_then(Value::as_str)
        .unwrap_or("sg90-opposite")
        .to_ascii_lowercase();
    if motor == "sg90-shaft" {
        return make_sg90_shaft(params);
    }
    if motor == "sg90-side-shaft" {
        return make_sg90_side_shaft(params);
    }
    if motor != "sg90-opposite" {
        return Err(invalid(
            "motor",
            "must be SG90 opposite shaft, SG90 servo shaft or SG90 side shaft",
        ));
    }
    // The brick cradle keeps its 24 mm footprint with the 11.8 mm cavity width.
    let (middle, support_length, support_width) = (5_u32, 24.0, 11.8);
    let brick_pattern = params
        .get("brick_pattern")
        .and_then(Value::as_str)
        .unwrap_or("around");
    if !["sides", "front", "around"].contains(&brick_pattern) {
        return Err(invalid("brick_pattern", "must be sides, front or around"));
    }
    let place = flag(params, "place_beside", true)?;
    let preview = is_preview()?;
    let grid_x = middle as f64 * BRICK_SIZE;
    let support_start = grid_x / 2.0 - support_length / 2.0;
    // Start the cradle one brick row behind the front row; its shaft stays on the middle row at Y=12.
    let support_y = BRICK_SIZE;
    let (family, dimensions) = ("Motors SG90 opposite shaft", "3-5-3");
    let body = unique_body_name(family, dimensions)?;

    let brick_positions = sg90_brick_positions(brick_pattern, grid_x, support_start, support_y);
    build_sg90_motor_body(
        &body,
        grid_x,
        support_start,
        support_y,
        support_length,
        support_width,
        &brick_positions,
        preview,
    )?;
    let offset = into_component(
        &body,
        Settle {
            place,
            align_y: false,
            ground_z: true,
        },
    )?;
    Ok(json!({
        "motor": "sg90-opposite",
        "layout": "3-5-3",
        "grid": [3, middle, 1],
        "brick_pattern": brick_pattern,
        "bricks": brick_positions.len() as u32,
        "body": body,
        "component": body,
        "offset": offset,
        "preview": preview,
    })
    .to_string())
}

/// Builds the fixed 2-5-2 SG90 side-shaft support from the supplied sg90_shaft.sc profile.
fn make_sg90_side_shaft(params: &Value) -> Result<String, PluginError> {
    let brick_pattern = params
        .get("brick_pattern")
        .and_then(Value::as_str)
        .unwrap_or("around");
    if !["sides", "front", "around"].contains(&brick_pattern) {
        return Err(invalid("brick_pattern", "must be sides, front or around"));
    }
    let place = flag(params, "place_beside", true)?;
    let preview = is_preview()?;
    let body = unique_body_name("Motors SG90 side shaft", "2-5-2")?;
    let brick_positions = sg90_side_shaft_brick_positions(brick_pattern);
    build_sg90_side_shaft_body(&body, &brick_positions, preview)?;
    let offset = into_component(
        &body,
        Settle {
            place,
            align_y: false,
            ground_z: true,
        },
    )?;
    Ok(json!({
        "motor": "sg90-side-shaft",
        "layout": "2-5-2",
        "grid": [3, 5, 1],
        "brick_pattern": brick_pattern,
        "bricks": brick_positions.len() as u32,
        "body": body,
        "component": body,
        "offset": offset,
        "preview": preview,
    })
    .to_string())
}

/// Returns brick centers for the SG90 side-shaft support (2 bricks on each side, 3 or 5 in front).
fn sg90_side_shaft_brick_positions(pattern: &str) -> Vec<[f64; 2]> {
    let mut positions = Vec::new();
    if pattern == "sides" {
        for x in [4.0, 36.0] {
            positions.extend([4.0, 12.0].map(|y| [x, y]));
        }
    }
    if pattern == "front" {
        positions.extend([12.0, 20.0, 28.0].map(|x| [x, 20.0]));
    }
    if pattern == "around" {
        positions.extend([4.0, 12.0, 20.0, 28.0, 36.0].map(|x| [x, 20.0]));
        for x in [4.0, 36.0] {
            positions.extend([4.0, 12.0].map(|y| [x, y]));
        }
    }
    positions
}

/// Builds the SG90 side-shaft U-profile (16 × 24 × 4 mm) and 1.2 mm center pad from sg90_shaft.sc.
fn build_sg90_side_shaft_body(
    body: &str,
    brick_positions: &[[f64; 2]],
    preview: bool,
) -> Result<(), PluginError> {
    // Rotate sg90_shaft.sc by 90° so it opens along -Y and its closed back touches the front row at Y=16.
    let place_point = |x: f64, y: f64| [20.0 - y, x + 5.375];
    let outer = [
        [-5.375, -12.0],
        [10.625, -12.0],
        [10.625, 12.0],
        [-5.375, 12.0],
        [-5.375, 6.1],
        [5.375, 6.1],
        [5.375, -6.1],
        [-5.375, -6.1],
    ]
    .map(|[x, y]| place_point(x, y));
    run(
        "sketch.create",
        json!({"plane":"XY", "name":format!("{body} U profile")}),
    )?;
    run("sketch.line", json!({"closed":true,"points":outer}))?;
    run("sketch.finish", json!({}))?;
    run(
        "solid.extrude",
        json!({"distance":4.0,"operation":"new","name":format!("{body} U extrusion"),"body_name":body}),
    )?;

    let mut tools = Vec::with_capacity(brick_positions.len());
    for (index, [x, y]) in brick_positions.iter().enumerate() {
        let brick = format!("{body} brick {}", index + 1);
        let brick_x = if (*x - 4.0).abs() < f64::EPSILON {
            *x + 0.01
        } else if (*x - 36.0).abs() < f64::EPSILON {
            *x - 0.01
        } else {
            *x
        };
        brick_up(&brick, [brick_x, *y, BRICK_HEIGHT / 2.0], preview)?;
        tools.push(brick);
    }
    let refs: Vec<&str> = tools.iter().map(String::as_str).collect();
    join(body, &refs)?;

    // Exact 4.4 × 12.2 × 1.2 mm pad and Ø1.3 mm fixing hole from sg90_shaft.sc.
    let [hole_x, hole_y] = place_point(2.875, 0.0);
    let pad =
        [[0.975, -6.1], [5.375, -6.1], [5.375, 6.1], [0.975, 6.1]].map(|[x, y]| place_point(x, y));
    run(
        "sketch.create",
        json!({"plane":"XY","name":format!("{body} center pad")}),
    )?;
    run("sketch.line", json!({"closed":true,"points":pad}))?;
    run(
        "sketch.circle.center",
        json!({"center":[hole_x, hole_y],"radius":0.65}),
    )?;
    run("sketch.finish", json!({}))?;
    run(
        "solid.extrude",
        json!({"distance":1.2,"operation":"join","name":format!("{body} center pad extrusion")}),
    )?;
    if !preview {
        run(
            "solid.chamfer",
            json!({
                "body": body,
                "distance": 0.4,
                "tangent_chain": false,
                "edges": [[hole_x - 0.65, hole_y, 1.2]],
            }),
        )?;
    }

    Ok(())
}

/// Builds three brick cells with the current sg90_center cube as the middle cell.
fn make_sg90_shaft(params: &Value) -> Result<String, PluginError> {
    let place = flag(params, "place_beside", true)?;
    let preview = is_preview()?;
    let root = unique_body_name("Motors SG90 shaft", "3-hole")?;
    let left = format!("{root} left brick");
    let right = format!("{root} right brick");

    build_sg90_center_body(&root, [12.0, 4.0])?;
    brick_up(&left, [4.01, 4.0, BRICK_HEIGHT / 2.0], preview)?;
    brick_up(&right, [19.99, 4.0, BRICK_HEIGHT / 2.0], preview)?;
    join(&root, &[left.as_str(), right.as_str()])?;
    let offset = into_component(
        &root,
        Settle {
            place,
            align_y: false,
            ground_z: true,
        },
    )?;
    Ok(json!({
        "motor": "sg90-shaft",
        "grid": [3, 1, 1],
        "bricks": 2,
        "center": "sg90_center",
        "body": root,
        "component": root,
        "offset": offset,
        "preview": preview,
    })
    .to_string())
}

/// Recreates the source sketch, its two extrusions and the 0.2 mm cube-edge chamfer.
fn build_sg90_center_body(body: &str, origin: [f64; 2]) -> Result<(), PluginError> {
    let document: Value = serde_json::from_str(include_str!("../assets/motors/sg90_center.json"))
        .map_err(|error| invalid("sg90_center", error))?;
    let features = document
        .get("features")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("sg90_center", "missing feature list"))?;
    let sketch_data = features
        .iter()
        .find(|feature| feature.get("type").and_then(Value::as_str) == Some("sketch"))
        .and_then(|feature| feature.get("sketch"))
        .ok_or_else(|| invalid("sg90_center", "missing source sketch"))?;
    let curves = sketch_data
        .get("curves")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("sg90_center", "missing source sketch curves"))?;
    let points = sketch_data
        .get("points")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("sg90_center", "missing source sketch points"))?;
    let sketch = unique_feature_name(&format!("{body} centre profile"))?;
    run(
        "sketch.create",
        json!({
            "name": sketch,
            "plane": {
                "origin": [origin[0], origin[1], 0.0],
                "x_dir": [1.0, 0.0, 0.0],
                "y_dir": [0.0, 1.0, 0.0],
            },
        }),
    )?;

    let mut spline_circle = None;
    for curve in curves {
        if curve.get("type").and_then(Value::as_str) != Some("circle") {
            continue;
        }
        let radius = curve
            .get("r")
            .and_then(Value::as_f64)
            .ok_or_else(|| invalid("sg90_center", "a source circle has no radius"))?;
        let made = reply(
            "sketch.circle.center",
            json!({"sketch": sketch, "center": [0.0, 0.0], "radius": radius}),
        )?;
        if (radius - 2.6).abs() < 1e-9 {
            spline_circle = made
                .get("curves")
                .and_then(Value::as_array)
                .and_then(|items| items.first())
                .and_then(Value::as_str)
                .map(str::to_string);
        }
    }
    let spline_circle =
        spline_circle.ok_or_else(|| invalid("sg90_center", "missing 5.2 mm spline circle"))?;

    let mut spoke_groups: Vec<(usize, Vec<[f64; 2]>)> = Vec::new();
    for curve in curves {
        if curve.get("type").and_then(Value::as_str) != Some("line")
            || curve
                .get("construction")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        {
            continue;
        }
        let a_index = curve
            .get("a")
            .and_then(Value::as_u64)
            .ok_or_else(|| invalid("sg90_center", "a source line has no start point"))?
            as usize;
        let b_index = curve
            .get("b")
            .and_then(Value::as_u64)
            .ok_or_else(|| invalid("sg90_center", "a source line has no end point"))?
            as usize;
        let a = source_sketch_point(points, a_index)?;
        let b = source_sketch_point(points, b_index)?;
        let line_point = |point: [f64; 2]| {
            let radius = (point[0] * point[0] + point[1] * point[1]).sqrt();
            if (radius - 2.6).abs() < 1e-5 {
                Value::String(format!("on:{spline_circle}:{},{}", point[0], point[1]))
            } else {
                json!(point)
            }
        };
        run(
            "sketch.line",
            json!({"sketch": sketch, "points": [line_point(a), line_point(b)]}),
        )?;

        let a_radius = (a[0] * a[0] + a[1] * a[1]).sqrt();
        let b_radius = (b[0] * b[0] + b[1] * b[1]).sqrt();
        let (inner_index, outer) = if (a_radius - 2.2).abs() < 1e-5 && (b_radius - 2.6).abs() < 1e-5
        {
            (Some(a_index), Some(b))
        } else if (b_radius - 2.2).abs() < 1e-5 && (a_radius - 2.6).abs() < 1e-5 {
            (Some(b_index), Some(a))
        } else {
            (None, None)
        };
        if let (Some(inner_index), Some(outer)) = (inner_index, outer) {
            let group = spoke_groups
                .iter_mut()
                .find(|(index, _)| *index == inner_index);
            if let Some((_, outer_points)) = group {
                outer_points.push(outer);
            } else {
                spoke_groups.push((inner_index, vec![outer]));
            }
        }
    }
    run("sketch.finish", json!({}))?;

    let extrusion_features: Vec<&Value> = features
        .iter()
        .filter(|feature| feature.get("type").and_then(Value::as_str) == Some("extrude"))
        .collect();
    if extrusion_features.len() != 2 || spoke_groups.len() != 8 {
        return Err(invalid(
            "sg90_center",
            "expected two extrusions and eight centre spokes in the source design",
        ));
    }
    let first_distance = source_extrusion_distance(extrusion_features[0])?;
    run(
        "solid.extrude",
        json!({
            "sketch": sketch,
            "profiles": [{"point": [0.0, 1.8]}],
            "distance": first_distance,
            "direction": "positive",
            "operation": "new_body",
            "body_name": body,
            "name": format!("{body} centre base"),
        }),
    )?;

    let mut profiles = vec![json!({"point": [0.0, -3.0]})];
    for (inner_index, outer_points) in &spoke_groups {
        if outer_points.len() != 2 {
            return Err(invalid(
                "sg90_center",
                "a centre spoke must have two outer points",
            ));
        }
        let inner = source_sketch_point(points, *inner_index)?;
        let centroid = [
            (inner[0] + outer_points[0][0] + outer_points[1][0]) / 3.0,
            (inner[1] + outer_points[0][1] + outer_points[1][1]) / 3.0,
        ];
        profiles.push(json!({"point": centroid}));
    }
    let second_distance = source_extrusion_distance(extrusion_features[1])?;
    run(
        "solid.extrude",
        json!({
            "sketch": sketch,
            "profiles": profiles,
            "distance": second_distance,
            "direction": "positive",
            "operation": "join",
            "targets": [body],
            "name": format!("{body} cube and centre"),
        }),
    )?;
    chamfer(body, [origin[0], origin[1], BRICK_HEIGHT / 2.0])?;
    Ok(())
}

fn source_sketch_point(points: &[Value], index: usize) -> Result<[f64; 2], PluginError> {
    let position = points
        .get(index)
        .and_then(|point| point.get("pos"))
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("sg90_center", "a source sketch point has no position"))?;
    let x = position
        .first()
        .and_then(Value::as_f64)
        .ok_or_else(|| invalid("sg90_center", "a source sketch point has no X coordinate"))?;
    let y = position
        .get(1)
        .and_then(Value::as_f64)
        .ok_or_else(|| invalid("sg90_center", "a source sketch point has no Y coordinate"))?;
    Ok([x, y])
}

fn source_extrusion_distance(feature: &Value) -> Result<f64, PluginError> {
    feature
        .get("extent")
        .and_then(|extent| extent.get("distance"))
        .and_then(Value::as_str)
        .and_then(|distance| distance.parse().ok())
        .ok_or_else(|| invalid("sg90_center", "an extrusion has no numeric distance"))
}

/// Builds the SG90 support from the supplied U-profile and pierced rear reinforcement.
fn build_sg90_motor_body(
    body: &str,
    grid_x: f64,
    support_start: f64,
    support_y: f64,
    support_length: f64,
    support_width: f64,
    brick_positions: &[[f64; 2]],
    preview: bool,
) -> Result<(), PluginError> {
    let centre_x = support_start + 12.0;
    // Rotate the submitted U by 90° so it opens away from the three-brick front row.
    let dy = support_y + 4.0;
    let place_point = |x: f64, y: f64| [centre_x - y, dy + x - 2.125];
    let half_len = support_length / 2.0;
    let half_width = support_width / 2.0;
    let profile_start = 2.125 - half_len;
    let profile_end = 2.125 + half_len;
    let closing_bar = if support_width < 12.0 { 4.25 } else { 0.0 };
    let slot_end = profile_end - closing_bar;
    let outer = [
        [profile_start, -12.0],
        [profile_end, -12.0],
        [profile_end, 12.0],
        [profile_start, 12.0],
        [profile_start, half_width],
        [slot_end, half_width],
        [slot_end, -half_width],
        [profile_start, -half_width],
    ]
    .map(|[x, y]| place_point(x, y));
    run(
        "sketch.create",
        json!({"plane":"XY", "name":format!("{body} U profile")}),
    )?;
    run("sketch.line", json!({"closed":true,"points":outer}))?;
    run("sketch.finish", json!({}))?;
    run(
        "solid.extrude",
        json!({"distance":4.0,"operation":"new","name":format!("{body} U extrusion"),"body_name":body}),
    )?;

    let mut tools = Vec::new();
    for (index, [x, y]) in brick_positions.iter().enumerate() {
        let brick = format!("{body} brick {}", index + 1);
        let seam_overlap =
            if (*x - 4.0).abs() < f64::EPSILON || (*x - (grid_x - 4.0)).abs() < f64::EPSILON {
                0.02
            } else {
                0.0
            };
        let brick_x = if (*x - 4.0).abs() < f64::EPSILON {
            *x + seam_overlap / 2.0
        } else if (*x - (grid_x - 4.0)).abs() < f64::EPSILON {
            *x - seam_overlap / 2.0
        } else {
            *x
        };
        brick_up(&brick, [brick_x, *y, BRICK_HEIGHT / 2.0], preview)?;
        tools.push(brick);
    }
    let refs: Vec<&str> = tools.iter().map(String::as_str).collect();
    join(body, &refs)?;

    // Add the exact 4.4 × 12.2 mm rear pad and Ø1.3 mm fixing hole from the supplied model.
    let [hole_x, hole_y] = place_point(7.375, 0.0);
    let pad =
        [[5.475, -6.1], [9.875, -6.1], [9.875, 6.1], [5.475, 6.1]].map(|[x, y]| place_point(x, y));
    run(
        "sketch.create",
        json!({"plane":"XY","name":format!("{body} rear reinforcement")}),
    )?;
    run("sketch.line", json!({"closed":true,"points":pad}))?;
    run(
        "sketch.circle.center",
        json!({"center":[hole_x,hole_y],"radius":0.65}),
    )?;
    run("sketch.finish", json!({}))?;
    run(
        "solid.extrude",
        json!({"distance":3.0,"operation":"join","name":format!("{body} rear pad")}),
    )?;
    if !preview {
        run(
            "solid.chamfer",
            json!({
                "body": body,
                "distance": 0.4,
                "tangent_chain": false,
                "edges": [[hole_x - 0.65, hole_y, 3.0]],
            }),
        )?;
    }

    Ok(())
}

/// Bricks stay outside the inside plate; the front row sits on the far side of the cradle.
fn sg90_brick_positions(
    pattern: &str,
    grid_x: f64,
    support_start: f64,
    support_y: f64,
) -> Vec<[f64; 2]> {
    let side_x = [4.0, grid_x - 4.0];
    let mut positions = Vec::new();
    if pattern == "sides" {
        for x in side_x {
            positions.extend([support_y - 4.0, support_y + 4.0, support_y + 12.0].map(|y| [x, y]));
        }
    }
    if pattern == "front" {
        let front_y = support_y + 20.0;
        positions.extend(
            [
                support_start + 4.0,
                support_start + 12.0,
                support_start + 20.0,
            ]
            .map(|x| [x, front_y]),
        );
    }
    if pattern == "around" {
        // Five bricks at the front and three on each side make eleven total.
        let front_x = vec![4.0, 12.0, 20.0, 28.0, 36.0];
        let front_y = support_y + 20.0;
        positions.extend(front_x.into_iter().map(|x| [x, front_y]));
        for x in side_x {
            positions.extend([support_y - 4.0, support_y + 4.0, support_y + 12.0].map(|y| [x, y]));
        }
    }
    positions
}

/// Builds one of the four cover styles shown in the Ext selector.
fn make_cover(params: &Value) -> Result<String, PluginError> {
    let cover_type = params
        .get("cover_type")
        .and_then(Value::as_str)
        .unwrap_or("CPC")
        .to_ascii_uppercase();
    if !["CPC", "CP", "CPV", "CPW"].contains(&cover_type.as_str()) {
        return Err(invalid("cover_type", "must be CPC, CP, CPV or CPW"));
    }
    let length = count_range(params, "length", 5, 2, MAX_PER_SIDE)?;
    let width = count_range(params, "width", 4, 2, MAX_PER_SIDE)?;
    let wall = number(params, "wall_thickness", 1.0, 0.4, 7.5)?;
    let height = if cover_type == "CPC" {
        count_range(params, "height", 3, 2, MAX_PER_SIDE)?
    } else {
        0
    };
    let place = flag(params, "place_beside", true)?;
    let preview = is_preview()?;
    let width_mm = width as f64 * BRICK_SIZE;
    let length_mm = length as f64 * BRICK_SIZE;
    let height_mm = height as f64 * BRICK_SIZE;
    let dimensions = if cover_type == "CPC" {
        format!(
            "{cover_type}-{length}x{width}x{height}-{}",
            millimetres(wall)
        )
    } else {
        format!("{cover_type}-{length}x{width}-{}", millimetres(wall))
    };
    let body = unique_body_name("Cover", &dimensions)?;
    let mut tools = Vec::new();

    match cover_type.as_str() {
        "CPC" => build_cover_box(
            &body, length_mm, width_mm, height_mm, wall, &mut tools, preview,
        )?,
        "CP" => {
            build_cover_plate(&body, width_mm, length_mm, wall, BRICK_SIZE)?;
            add_cover_corners(&body, width_mm, length_mm, preview, &mut tools)?;
        }
        "CPV" => {
            build_cover_plate(&body, width_mm, length_mm, wall, BRICK_HEIGHT)?;
            for (index, (x, y)) in cover_corners(width_mm, length_mm).into_iter().enumerate() {
                let support = format!("{body}__vertical_corner{index}");
                build_cover_brick_x(
                    &support,
                    [
                        x.signum() * (width_mm / 2.0 - BRICK_HEIGHT / 2.0),
                        y,
                        (BRICK_SIZE - BRICK_HEIGHT) / 2.0,
                    ],
                    preview,
                )?;
                tools.push(support);
            }
        }
        "CPW" => {
            build_cover_plate(&body, width_mm, length_mm, wall, BRICK_SIZE)?;
            add_cover_corners(&body, width_mm, length_mm, preview, &mut tools)?;
            add_cover_wall(
                &format!("{body}__wall"),
                width_mm,
                length_mm,
                wall,
                BRICK_HEIGHT,
                &mut tools,
            )?;
        }
        _ => unreachable!("cover_type is validated"),
    }

    join_cover_tools(&body, &tools)?;
    let offset = into_component(
        &body,
        Settle {
            place,
            align_y: true,
            ground_z: true,
        },
    )?;
    Ok(json!({
        "cover_type": cover_type,
        "length": length,
        "width": width,
        "height": if height == 0 { Value::Null } else { json!(height) },
        "wall_thickness_mm": wall,
        "body": body,
        "component": body,
        "preview": preview,
        "offset": offset,
    })
    .to_string())
}

/// The CP, CPV and CPW floor has four open corner pockets for its corner fittings.
fn build_cover_plate(
    body: &str,
    width: f64,
    length: f64,
    thickness: f64,
    corner_opening_x: f64,
) -> Result<(), PluginError> {
    let plate_center_z = (thickness - BRICK_HEIGHT) / 2.0;
    // Align the plate's lower face with the corner bricks' bases (their bottom is -2 mm).
    cover_box(body, width, length, thickness, [0.0, 0.0, plate_center_z])?;
    let mut cutters = Vec::new();
    for (index, (x, y)) in cover_corners(width, length).into_iter().enumerate() {
        let cutter = format!("{body}__floor_corner_cut{index}");
        let cutter_center_x = x.signum() * (width / 2.0 - corner_opening_x / 2.0);
        cover_box(
            &cutter,
            corner_opening_x,
            BRICK_SIZE,
            thickness + 2.0,
            [cutter_center_x, y, plate_center_z],
        )?;
        cutters.push(cutter);
    }
    cut(body, &cutters)?;
    Ok(())
}

/// The four standard flat corner bricks of CP and CPW.
fn add_cover_corners(
    body: &str,
    width: f64,
    length: f64,
    preview: bool,
    tools: &mut Vec<String>,
) -> Result<(), PluginError> {
    for (index, (x, y)) in cover_corners(width, length).into_iter().enumerate() {
        let corner = format!("{body}__corner{index}");
        brick_up(&corner, [x, y, 0.0], preview)?;
        tools.push(corner);
    }
    Ok(())
}

/// Adds the open-top CPC walls and their four horizontal-axis corner fittings.
fn build_cover_box(
    body: &str,
    width: f64,
    length: f64,
    height: f64,
    wall: f64,
    tools: &mut Vec<String>,
    preview: bool,
) -> Result<(), PluginError> {
    cover_box(body, width, length, wall, [0.0, 0.0, wall / 2.0])?;
    let full_height = height;
    let side_lower_height = (height - BRICK_SIZE).max(0.0);
    for (side, sign) in [("left", -1.0), ("right", 1.0)] {
        add_cover_box_piece(
            &format!("{body}__{side}_lower"),
            wall,
            length,
            side_lower_height,
            [
                sign * (width / 2.0 - wall / 2.0),
                0.0,
                side_lower_height / 2.0,
            ],
            tools,
        )?;
        let upper_length = length - 2.0 * BRICK_SIZE;
        if upper_length > 0.0 {
            add_cover_box_piece(
                &format!("{body}__{side}_upper"),
                wall,
                upper_length,
                BRICK_SIZE,
                [
                    sign * (width / 2.0 - wall / 2.0),
                    0.0,
                    height - BRICK_SIZE / 2.0,
                ],
                tools,
            )?;
        }
    }
    for (side, sign) in [("front", -1.0), ("back", 1.0)] {
        add_cover_box_piece(
            &format!("{body}__{side}"),
            width,
            wall,
            full_height,
            [0.0, sign * (length / 2.0 - wall / 2.0), height / 2.0],
            tools,
        )?;
    }
    for (index, (x, y)) in cover_corners(width, length).into_iter().enumerate() {
        let support = format!("{body}__top_corner{index}");
        build_cover_brick_x(
            &support,
            [x.signum() * (width / 2.0 - 2.0), y, height - 4.0],
            preview,
        )?;
        tools.push(support);
    }
    Ok(())
}

/// Adds the four short perimeter walls used by CPW.
fn add_cover_wall(
    prefix: &str,
    width: f64,
    length: f64,
    thickness: f64,
    wall_height: f64,
    tools: &mut Vec<String>,
) -> Result<(), PluginError> {
    for (index, (x, y, dx, dy)) in [
        (-width / 2.0 + thickness / 2.0, 0.0, thickness, length),
        (width / 2.0 - thickness / 2.0, 0.0, thickness, length),
        (
            0.0,
            -length / 2.0 + thickness / 2.0,
            width - 2.0 * thickness,
            thickness,
        ),
        (
            0.0,
            length / 2.0 - thickness / 2.0,
            width - 2.0 * thickness,
            thickness,
        ),
    ]
    .iter()
    .enumerate()
    {
        add_cover_box_piece(
            &format!("{prefix}{index}"),
            *dx,
            *dy,
            wall_height,
            [*x, *y, wall_height / 2.0 - BRICK_HEIGHT / 2.0],
            tools,
        )?;
    }
    Ok(())
}

/// A HackBricks corner fitting stood vertically, with its hourglass hole along X.
fn build_cover_brick_x(body: &str, center: [f64; 3], preview: bool) -> Result<(), PluginError> {
    cover_box(body, BRICK_HEIGHT, BRICK_SIZE, BRICK_SIZE, center)?;
    if preview {
        run(
            "solid.cylinder",
            json!({
                "radius": 2.6,
                "height": BRICK_HEIGHT + 2.0,
                "base": [center[0] - BRICK_HEIGHT / 2.0 - 1.0, center[1], center[2]],
                "axis": X,
                "operation": "cut",
                "targets": [body],
            }),
        )?;
    } else {
        for (x, radius, top_radius) in [
            (center[0] - BRICK_HEIGHT / 2.0, 3.4, 2.6),
            (center[0], 2.6, 3.4),
        ]
        .iter()
        {
            run(
                "solid.cone",
                json!({
                    "radius": radius,
                    "top_radius": top_radius,
                    "height": BRICK_HEIGHT / 2.0,
                    "base": [x, center[1], center[2]],
                    "axis": X,
                    "operation": "cut",
                    "targets": [body],
                }),
            )?;
        }
    }
    Ok(())
}

fn add_cover_box_piece(
    name: &str,
    x_length: f64,
    y_length: f64,
    height: f64,
    center: [f64; 3],
    tools: &mut Vec<String>,
) -> Result<(), PluginError> {
    if height <= 0.0 || x_length <= 0.0 || y_length <= 0.0 {
        return Ok(());
    }
    cover_box(name, x_length, y_length, height, center)?;
    tools.push(name.to_owned());
    Ok(())
}

fn cover_box(
    body: &str,
    x_length: f64,
    y_length: f64,
    height: f64,
    center: [f64; 3],
) -> Result<(), PluginError> {
    run(
        "solid.box",
        json!({
            "length": x_length,
            "width": y_length,
            "height": height,
            "center": center,
            "body_name": body,
        }),
    )
}

fn join_cover_tools(body: &str, tools: &[String]) -> Result<(), PluginError> {
    let refs: Vec<&str> = tools.iter().map(String::as_str).collect();
    join(body, &refs)
}

fn cover_corners(width: f64, length: f64) -> [(f64, f64); 4] {
    let x = width / 2.0 - BRICK_SIZE / 2.0;
    let y = length / 2.0 - BRICK_SIZE / 2.0;
    [(-x, -y), (x, -y), (-x, y), (x, y)]
}

/// Builds one HackBricks-sized gear, or a meshing pair, from native solids.
fn make_gears(params: &Value) -> Result<String, PluginError> {
    let preview = is_preview()?;
    let teeth_a = gear_teeth(params, "teeth_a", 16)?;
    let paired = flag(params, "paired", false)?;
    let teeth_b = if paired {
        Some(gear_teeth(params, "teeth_b", 16)?)
    } else {
        None
    };
    if teeth_b.is_some_and(|b| b > teeth_a) {
        return Err(invalid("teeth_b", "must be no larger than the first gear"));
    }
    let place = flag(params, "place_beside", true)?;
    let description = match teeth_b {
        Some(b) => format!("{teeth_a}-{b}"),
        None => teeth_a.to_string(),
    };
    let root = unique_body_name("Gear", &description)?;
    let bodies = vec![root.clone()];
    build_gear_body(
        &root,
        teeth_a,
        if teeth_b.is_some() {
            GearHoles::Center
        } else {
            GearHoles::HackBricksPattern
        },
        preview,
    )?;
    if let Some(b) = teeth_b {
        let second = format!("{root} second");
        build_gear_body(&second, b, GearHoles::Center, preview)?;
        run(
            "solid.move",
            json!({"bodies": [second], "translate": [0.0, 0.0, 4.0]}),
        )?;
        join(&root, &[second.as_str()])?;
    }
    settle_bodies(
        &bodies,
        Settle {
            place,
            align_y: false,
            ground_z: true,
        },
    )?;
    let made = reply("component.from_bodies", json!({"bodies": bodies}))?;
    if !made
        .get("components")
        .and_then(Value::as_array)
        .is_some_and(|items| !items.is_empty())
    {
        return Err(invalid(
            "component",
            "the gears were not made into a component",
        ));
    }
    Ok(
        json!({"teeth_a": teeth_a, "teeth_b": teeth_b, "bodies": bodies, "component": root})
            .to_string(),
    )
}

fn gear_teeth(params: &Value, field: &str, default: u32) -> Result<u32, PluginError> {
    let teeth = match params.get(field) {
        None | Some(Value::Null) => default,
        Some(Value::String(value)) => value
            .parse::<u32>()
            .map_err(|_| invalid(field, "must be 16, 32, 48 or 64"))?,
        Some(Value::Number(value)) => value
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| invalid(field, "must be 16, 32, 48 or 64"))?,
        Some(_) => return Err(invalid(field, "must be 16, 32, 48 or 64")),
    };
    if ![16, 32, 48, 64].contains(&teeth) {
        return Err(invalid(field, "must be 16, 32, 48 or 64"));
    }
    Ok(teeth)
}

/// Native module-1 spur gear with a polygonal involute profile; a pair gets a centre hole in each
/// wheel and a standalone gets the SCAD HackBricks pattern.
fn build_gear_body(
    body: &str,
    teeth: u32,
    holes: GearHoles,
    preview: bool,
) -> Result<(), PluginError> {
    const THICKNESS: f64 = 4.0;
    let sketch = format!("{body} profile");
    run("sketch.create", json!({"name": sketch, "plane": "XY"}))?;
    let points = involute_gear_outline(teeth, preview);
    run(
        "sketch.line",
        json!({"sketch": sketch, "points": points, "closed": true}),
    )?;
    run("sketch.finish", json!({}))?;
    run(
        "solid.extrude",
        json!({
            "sketch": sketch,
            "profiles": [{"point": [0.0, 0.0]}],
            "distance": THICKNESS,
            "direction": "positive",
            "body_name": body,
            "name": format!("Create {teeth}-tooth gear"),
        }),
    )?;
    let mut hole_positions = vec![(0.0, 0.0)];
    if matches!(holes, GearHoles::HackBricksPattern) && !preview {
        let offsets: &[f64] = match teeth {
            16 => &[],
            32 => &[8.0],
            48 => &[8.0, 16.0],
            _ => &[8.0, 16.0, 24.0],
        };
        hole_positions.extend(
            offsets
                .iter()
                .flat_map(|d| [(*d, 0.0), (-*d, 0.0), (0.0, *d), (0.0, -*d)]),
        );
    }
    for (x, y) in hole_positions {
        run(
            "solid.cone",
            json!({
                "radius": 3.4, "top_radius": 2.6, "height": THICKNESS / 2.0,
                "base": [x, y, 0.0], "axis": "Z", "operation": "cut", "targets": [body],
            }),
        )?;
        run(
            "solid.cone",
            json!({
                "radius": 2.6, "top_radius": 3.4, "height": THICKNESS / 2.0,
                "base": [x, y, THICKNESS / 2.0], "axis": "Z", "operation": "cut", "targets": [body],
            }),
        )?;
    }
    Ok(())
}

/// Samples a module-1 involute outline into one closed sketch polyline. Short root and tip arcs
/// soften the transitions while the flank samples follow the involute from the base circle.
fn involute_gear_outline(teeth: u32, preview: bool) -> Vec<[f64; 2]> {
    let count = teeth as usize;
    let pitch_radius = teeth as f64 / 2.0;
    let root_radius = pitch_radius - 1.25;
    let outer_radius = pitch_radius + 1.0;
    let pressure = 20.0_f64.to_radians();
    let base_radius = pitch_radius * pressure.cos();
    let half_pitch = std::f64::consts::PI / teeth as f64;
    let pitch_half_thickness = std::f64::consts::PI / (2.0 * teeth as f64);
    let involute_pressure = pressure.tan() - pressure;
    let base_half_width = base_radius * (pitch_half_thickness + involute_pressure);
    let root_half_width = 1.1;
    let flank_segments = if preview { 2 } else { 6 };
    let root_arc_segments = if preview { 1 } else { 4 };
    let tip_arc_segments = if preview { 1 } else { 4 };
    let mut outline = Vec::with_capacity(
        count * (flank_segments * 2 + root_arc_segments * 2 + tip_arc_segments + 2),
    );

    for tooth in 0..count {
        let center = std::f64::consts::TAU * tooth as f64 / teeth as f64;
        let valley_angle = center - half_pitch;
        outline.push(polar_point(root_radius, valley_angle));

        let root_half_angle = (root_half_width / root_radius).atan();
        for sample in 1..=root_arc_segments {
            let f = sample as f64 / root_arc_segments as f64;
            outline.push(polar_point(
                root_radius,
                valley_angle + f * (half_pitch - root_half_angle),
            ));
        }

        for sample in 0..=flank_segments {
            let r =
                root_radius + (outer_radius - root_radius) * sample as f64 / flank_segments as f64;
            let half_width = involute_half_width(
                r,
                root_radius,
                base_radius,
                root_half_width,
                base_half_width,
                pitch_half_thickness,
                involute_pressure,
            );
            if sample == 0 {
                continue;
            }
            outline.push(polar_point(r, center - (half_width / r).atan()));
        }

        let tip_half_width = involute_half_width(
            outer_radius,
            root_radius,
            base_radius,
            root_half_width,
            base_half_width,
            pitch_half_thickness,
            involute_pressure,
        );
        let tip_left = center - (tip_half_width / outer_radius).atan();
        let tip_right = center + (tip_half_width / outer_radius).atan();
        for sample in 1..=tip_arc_segments {
            let f = sample as f64 / tip_arc_segments as f64;
            outline.push(polar_point(
                outer_radius,
                tip_left + f * (tip_right - tip_left),
            ));
        }

        for sample in (0..flank_segments).rev() {
            let r =
                root_radius + (outer_radius - root_radius) * sample as f64 / flank_segments as f64;
            let half_width = involute_half_width(
                r,
                root_radius,
                base_radius,
                root_half_width,
                base_half_width,
                pitch_half_thickness,
                involute_pressure,
            );
            outline.push(polar_point(r, center + (half_width / r).atan()));
        }

        let right_root_angle = center + root_half_angle;
        // The end of this arc lands exactly on the next tooth's `valley_angle`; leave that
        // endpoint to the next iteration so the closed polyline has no zero-length segment.
        for sample in 1..root_arc_segments {
            let f = sample as f64 / root_arc_segments as f64;
            outline.push(polar_point(
                root_radius,
                right_root_angle + f * (half_pitch - root_half_angle),
            ));
        }
    }
    outline
}

fn involute_half_width(
    radius: f64,
    root_radius: f64,
    base_radius: f64,
    root_half_width: f64,
    base_half_width: f64,
    pitch_half_thickness: f64,
    involute_pressure: f64,
) -> f64 {
    if radius < base_radius {
        let t = (radius - root_radius) / (base_radius - root_radius);
        return root_half_width + t * (base_half_width - root_half_width);
    }
    let alpha = (base_radius / radius).acos();
    radius * (pitch_half_thickness + involute_pressure - (alpha.tan() - alpha))
}

fn polar_point(radius: f64, angle: f64) -> [f64; 2] {
    [radius * angle.cos(), radius * angle.sin()]
}

impl DialogGuest for Plugin {
    fn update_fields(entry: String, values: String) -> Result<String, PluginError> {
        let (entry, fixed_value) =
            route_entry(&entry).ok_or_else(|| invalid("entry", format!("no entry `{entry}`")))?;
        let mut values: Value = serde_json::from_str(&values).map_err(|e| invalid("values", e))?;
        if let Some(value) = fixed_value {
            let field = if entry == "part" { "family" } else { "type" };
            values[field] = Value::String(value.to_owned());
        }
        let swap_mount_dimensions = entry == "part"
            && values.get("family").and_then(Value::as_str) == Some("M")
            && flag(&values, "swap_dimensions", false)?;
        let selected_preset =
            if entry == "part" && values.get("family").and_then(Value::as_str) == Some("M") {
                match values.get("mount_preset").and_then(Value::as_str) {
                    Some("esp32_devkit_v1_30") => Some((51.5, 28.2)),
                    Some("rc522") => Some((60.0, 40.0)),
                    Some("arduino_nano_classic") => Some((45.0, 18.0)),
                    Some("raspberry_pi_pico") => Some((51.0, 21.0)),
                    Some("lolin_d1_mini_v4") => Some((34.2, 25.6)),
                    Some("nodemcu_esp8266_v1") => Some((48.26, 25.4)),
                    Some("one_button") => Some((19.5, 13.3)),
                    _ => None,
                }
            } else {
                None
            };
        let mount_preset_applied = selected_preset.is_some();
        let mut patch = serde_json::Map::new();
        if let Some((length, width)) = selected_preset {
            patch.insert("board_length".to_string(), json!({"value": length}));
            patch.insert("board_width".to_string(), json!({"value": width}));
            patch.insert("mount_preset".to_string(), json!({"value": ""}));
        }
        if swap_mount_dimensions {
            if let (Some(length), Some(width)) = (
                values.get("board_length").cloned(),
                values.get("board_width").cloned(),
            ) {
                patch.insert("board_length".to_string(), json!({"value": width}));
                patch.insert("board_width".to_string(), json!({"value": length}));
            }
            patch.insert("swap_dimensions".to_string(), json!({"value": false}));
        }
        if !flag(&values, "remember", false)? {
            return Ok(Value::Object(patch).to_string());
        }
        let metadata = reply(
            "document.inspect",
            json!({
                "bodies": false,
                "measure": false,
                "timeline": false,
            }),
        )?;
        let metadata = metadata.get("metadata").unwrap_or(&Value::Null);
        let mut values = values;
        let initial = fixed_value.is_none() && initial_dialog_values(entry, &values);
        if initial {
            if let (Some(last_key), Some(field)) = (last_settings_key(entry), selector_field(entry))
            {
                if let Some(last) = metadata
                    .get(last_key)
                    .and_then(|value| value.get(field))
                    .and_then(Value::as_str)
                {
                    values[field] = Value::String(last.to_string());
                }
            }
        }
        let Some(key) = settings_key(entry, &values) else {
            return Ok(Value::Object(patch).to_string());
        };
        let Some(stored) = metadata.get(&key) else {
            return Ok(Value::Object(patch).to_string());
        };
        if !stored.is_object() {
            return Ok(Value::Object(patch).to_string());
        }
        if let Some(fields) = stored.as_object() {
            for (name, value) in fields {
                if (mount_preset_applied || swap_mount_dimensions)
                    && matches!(name.as_str(), "board_length" | "board_width")
                {
                    continue;
                }
                patch.insert(name.clone(), json!({"value": value}));
            }
        }
        if initial {
            if let Some(field) = selector_field(entry) {
                patch.insert(field.to_string(), json!({"value": values[field]}));
            }
        }
        Ok(Value::Object(patch).to_string())
    }
}

fn selector_field(entry: &str) -> Option<&'static str> {
    match entry {
        "part" => Some("family"),
        "attach" => Some("type"),
        "motors" => Some("motor"),
        "cover" => Some("cover_type"),
        _ => None,
    }
}

fn settings_key(entry: &str, params: &Value) -> Option<String> {
    let kind = match entry {
        "part" => params.get("family").and_then(Value::as_str).unwrap_or("C"),
        "attach" => params
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("screw_easy"),
        "gears" => "gears",
        "spring" => "spring",
        "motors" => params
            .get("motor")
            .and_then(Value::as_str)
            .unwrap_or("sg90-opposite"),
        "cover" => params
            .get("cover_type")
            .and_then(Value::as_str)
            .unwrap_or("CPC"),
        _ => return None,
    };
    Some(format!("{REMEMBER_KEY_PREFIX}{entry}.{kind}"))
}

fn last_settings_key(entry: &str) -> Option<&'static str> {
    match entry {
        "part" => Some("io.hackbricks.settings.part.last"),
        "attach" => Some("io.hackbricks.settings.attach.last"),
        "motors" => Some("io.hackbricks.settings.motors.last"),
        "cover" => Some("io.hackbricks.settings.cover.last"),
        _ => None,
    }
}

fn setting_kind(entry: &str, params: &Value) -> Option<String> {
    match entry {
        "part" => Some(
            params
                .get("family")
                .and_then(Value::as_str)
                .unwrap_or("C")
                .to_string(),
        ),
        "attach" => Some(
            params
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("screw_easy")
                .to_string(),
        ),
        "gears" => Some("gears".to_string()),
        "spring" => Some("spring".to_string()),
        "motors" => Some(
            params
                .get("motor")
                .and_then(Value::as_str)
                .unwrap_or("sg90-opposite")
                .to_string(),
        ),
        "cover" => Some(
            params
                .get("cover_type")
                .and_then(Value::as_str)
                .unwrap_or("CPC")
                .to_string(),
        ),
        _ => None,
    }
}

fn initial_dialog_values(entry: &str, params: &Value) -> bool {
    match entry {
        "part" => {
            params.get("family").and_then(Value::as_str) == Some("C")
                && params.get("length").and_then(Value::as_i64) == Some(2)
                && params.get("width").and_then(Value::as_i64) == Some(2)
                && params.get("height").and_then(Value::as_i64) == Some(1)
                && params.get("place_beside").and_then(Value::as_bool) == Some(true)
        }
        "attach" => {
            params.get("type").and_then(Value::as_str) == Some("screw_easy")
                && params.get("length").and_then(Value::as_i64) == Some(3)
                && params
                    .get("smooth_length")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0)
                    == 0.0
                && params.get("place_beside").and_then(Value::as_bool) == Some(true)
        }
        "gears" => {
            params.get("teeth_a").and_then(Value::as_str) == Some("16")
                && params.get("paired").and_then(Value::as_bool) == Some(false)
                && params.get("teeth_b").and_then(Value::as_str) == Some("16")
                && params.get("place_beside").and_then(Value::as_bool) == Some(true)
        }
        "spring" => {
            params.get("before").and_then(Value::as_i64) == Some(2)
                && params.get("spring_length").and_then(Value::as_i64) == Some(3)
                && params.get("after").and_then(Value::as_i64) == Some(2)
                && params.get("place_beside").and_then(Value::as_bool) == Some(true)
        }
        "motors" => {
            params.get("motor").and_then(Value::as_str) == Some("sg90-opposite")
                && params.get("brick_pattern").and_then(Value::as_str) == Some("around")
                && params.get("place_beside").and_then(Value::as_bool) == Some(true)
        }
        "cover" => {
            params.get("cover_type").and_then(Value::as_str) == Some("CPC")
                && params.get("length").and_then(Value::as_i64) == Some(5)
                && params.get("width").and_then(Value::as_i64) == Some(4)
                && params.get("height").and_then(Value::as_i64) == Some(3)
                && params.get("wall_thickness").and_then(Value::as_f64) == Some(1.0)
                && params.get("place_beside").and_then(Value::as_bool) == Some(true)
        }
        _ => false,
    }
}

fn remembered_params(entry: &str, params: &Value) -> Value {
    let fields: &[&str] = match entry {
        "part" => match params.get("family").and_then(Value::as_str).unwrap_or("C") {
            "C" | "L" => &["length", "width", "height", "place_beside"],
            "LF" => &["length", "width", "place_beside"],
            "S" | "U" => &["length", "width", "depth", "height", "place_beside"],
            "T" => &["length", "place_beside"],
            "TC" => &["length", "width", "place_beside"],
            "M" => &[
                "board_length",
                "board_width",
                "show_board",
                "opposite_mount",
                "place_beside",
            ],
            _ => &[],
        },
        "attach" => match params
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("screw_easy")
        {
            "nut_easy" | "nut_hex" => &["height", "strong", "place_beside"],
            "locker" => &["length", "strong", "place_beside"],
            "screw_easy" | "screw_slot" => &["length", "smooth_length", "place_beside"],
            "clip_a" => &["length", "easy", "length_compensation", "place_beside"],
            "clip" | "clip_m4" => &["length", "length_compensation", "place_beside"],
            _ => &["length", "place_beside"],
        },
        "gears" => &["teeth_a", "paired", "teeth_b", "place_beside"],
        "spring" => &["before", "spring_length", "after", "place_beside"],
        "motors" => match params
            .get("motor")
            .and_then(Value::as_str)
            .unwrap_or("sg90-opposite")
        {
            "sg90-shaft" => &["place_beside"],
            _ => &["brick_pattern", "place_beside"],
        },
        "cover" => &[
            "length",
            "width",
            "height",
            "wall_thickness",
            "place_beside",
        ],
        _ => &[],
    };
    let mut result = serde_json::Map::new();
    for field in fields {
        if let Some(value) = params.get(*field) {
            result.insert((*field).to_string(), value.clone());
        }
    }
    Value::Object(result)
}

fn save_remembered(entry: &str, params: &Value) -> Result<(), PluginError> {
    let Some(key) = settings_key(entry, params) else {
        return Ok(());
    };
    run(
        "document.metadata.set",
        json!({"key": key, "value": remembered_params(entry, params)}),
    )?;
    if let Some(last_key) = last_settings_key(entry) {
        let field = selector_field(entry).expect("entries with last settings have a selector");
        run(
            "document.metadata.set",
            json!({
                "key": last_key,
                "value": {field: setting_kind(entry, params).unwrap_or_default()}
            }),
        )?;
    }
    Ok(())
}

/// The `part` entry: a HackBrick part from its `family`.
fn make_part(params: &Value) -> Result<String, PluginError> {
    let place = flag(params, "place_beside", true)?;
    let family = params
        .get("family")
        .and_then(Value::as_str)
        .unwrap_or("C")
        .to_ascii_uppercase();
    match family.as_str() {
        "C" => {
            let l = count(params, "length", 2)?;
            let w = count(params, "width", 2)?;
            let h = count(params, "height", 1)?;
            make_cells(
                "C",
                cube_cells(l, w, h),
                format!("{l}x{w}x{h}"),
                vec![l, w, h],
                place,
            )
        }
        "LF" => {
            let l = count(params, "length", 4)?;
            let w = count(params, "width", 2)?;
            make_cells(
                "LF",
                lf_cells(l, w),
                format!("{l}x{w}"),
                vec![l, w, 1],
                place,
            )
        }
        "L" => {
            let l = count(params, "length", 2)?;
            let w = count(params, "width", 2)?;
            let h = count(params, "height", 1)?;
            make_vertical("L", l, w, h, Top::None, vec![l, w, h], place)
        }
        "S" | "U" => {
            let l = count(params, "length", 2)?;
            let w = count(params, "width", 2)?;
            let d = count(params, "depth", 2)?;
            let h = count(params, "height", 1)?;
            let top = if family == "S" {
                Top::Far(d)
            } else {
                Top::Near(d)
            };
            make_vertical(&family, l, w, h, top, vec![l, w, d, h], place)
        }
        "T" => {
            let l = count(params, "length", 5)?;
            make_twist("T", l, place)
        }
        "TC" => {
            let l = count(params, "length", 5)?;
            let w = count(params, "width", 3)?;
            make_twist_corner("TC", l, w, place)
        }
        "M" => make_mount(params),
        _ => Err(invalid("family", format!("no family `{family}`"))),
    }
}

/// The M family: a Brick mount for a breakout board, from the board's length and width.
fn make_mount(params: &Value) -> Result<String, PluginError> {
    let place = flag(params, "place_beside", true)?;
    let board_length = number(params, "board_length", 27.0, 8.0, 240.0)?;
    let board_width = number(params, "board_width", 27.5, 5.0, 200.0)?;

    let holes = ((board_length + MOUNT_MARGIN + MOUNT_GUARD) / BRICK_SIZE).ceil() as u32;
    let row_len = holes as f64 * BRICK_SIZE;
    let x_shift = ((row_len - (board_length + MOUNT_MARGIN)) / 2.0).round();
    let y_shift = (((board_width + MOUNT_MARGIN) / BRICK_SIZE).ceil() * BRICK_SIZE
        - (board_width + MOUNT_MARGIN))
        / 2.0;
    let y_shift = y_shift.round();

    let preview = is_preview()?;
    let dims = format!("{}x{}", millimetres(board_length), millimetres(board_width));
    let body = unique_body_name("Brick mount", &dims)?;

    build_mount_support(&body, holes, row_len, x_shift, y_shift, preview)?;
    let centre_x = (-y_shift - MOUNT_CORNER + BRICK_SIZE) / 2.0;

    let show_board = flag(params, "show_board", false)?;
    let board_text = match params.get("board_text") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(value)) if value.chars().count() <= 40 => value.trim().to_string(),
        Some(Value::String(_)) => {
            return Err(invalid("board_text", "must be 40 characters or fewer"));
        }
        Some(_) => return Err(invalid("board_text", "must be text")),
    };
    let opposite_mount = flag(params, "opposite_mount", false)?;
    let mut group = vec![body.clone()];
    let row_center_x = BRICK_SIZE / 2.0 - centre_x;
    let mut opposite_body = None;

    if opposite_mount {
        let opposite_name = unique_body_name("Brick mount opposite", &dims)?;
        build_mount_support(&opposite_name, holes, row_len, x_shift, y_shift, preview)?;

        let row_spacing =
            ((board_width + BRICK_SIZE + MOUNT_MARGIN) / BRICK_SIZE).ceil() * BRICK_SIZE;
        run(
            "solid.move",
            json!({
                "bodies": [opposite_name],
                "axis": Z,
                "angle": "180 deg",
                "origin": [0.0, 0.0, 0.0],
            }),
        )?;
        run(
            "solid.move",
            json!({
                "bodies": [opposite_name],
                "translate": [2.0 * row_center_x - row_spacing, row_len, 0.0],
            }),
        )?;
        group.push(opposite_name.clone());
        opposite_body = Some(opposite_name);
    }

    let board_body = if show_board {
        let board_name = unique_body_name("Electronics board", &dims)?;
        // Keep the board in the same slot whether or not its opposite support is present. With
        // only one support, the board extends outward from its clamp rather than over the brick row.
        let board_center_x = row_center_x
            - ((board_width + BRICK_SIZE + MOUNT_MARGIN) / BRICK_SIZE).ceil() * BRICK_SIZE / 2.0;
        run(
            "solid.box",
            json!({
                "length": board_width,
                "width": board_length,
                "height": 1.6,
                "center": [board_center_x, row_len / 2.0, BRICK_HEIGHT / 2.0],
                "body_name": board_name,
            }),
        )?;
        if !board_text.is_empty() {
            engrave_board_text(&board_name, &board_text, board_center_x, row_len / 2.0)?;
        }
        run(
            "appearance.assign",
            json!({"bodies": [board_name], "color": "#2e9b55"}),
        )?;
        group.push(board_name.clone());
        Some(board_name)
    } else {
        None
    };

    let offset = settle_bodies(
        &group,
        Settle {
            place,
            align_y: true,
            ground_z: true,
        },
    )?;
    let made_component = reply("component.from_bodies", json!({"bodies": group}))?;
    if !made_component
        .get("components")
        .and_then(Value::as_array)
        .is_some_and(|components| !components.is_empty())
    {
        return Err(invalid(
            "component",
            "the new bodies were not made into a component",
        ));
    }
    Ok(json!({
        "family": "M",
        "type": "breakout",
        "board": [board_length, board_width],
        "holes": holes,
        "tabs": [x_shift, y_shift],
        "body": body,
        "component": body,
        "board_body": board_body,
        "opposite_body": opposite_body,
        "opposite_row_spacing_mm": if opposite_mount { ((board_width + BRICK_SIZE + MOUNT_MARGIN) / BRICK_SIZE).ceil() * BRICK_SIZE } else { 0.0 },
        "offset": offset,
    })
    .to_string())
}

/// Engraves centred lettering into the top of the optional 1.6 mm board body.
fn engrave_board_text(
    board: &str,
    text: &str,
    centre_x: f64,
    centre_y: f64,
) -> Result<(), PluginError> {
    let sketch = format!("{board} text sketch");
    run(
        "sketch.create",
        json!({
            "name": sketch,
            "plane": {
                "origin": [centre_x, centre_y, BRICK_HEIGHT / 2.0 + 0.8],
                "x_dir": [1.0, 0.0, 0.0],
                "y_dir": [0.0, 1.0, 0.0],
            },
        }),
    )?;
    let sketch_ref = sketch.as_str();
    let text_result = reply(
        "sketch.text",
        json!({
            "sketch": sketch_ref,
            "text": text,
            "at": [0.0, 0.0],
            "height": 3.0,
            "align": "center",
            "vertical_align": "middle",
        }),
    )?;
    let links = text_result
        .get("links")
        .and_then(Value::as_array)
        .cloned()
        .or_else(|| {
            text_result
                .get("link")
                .and_then(Value::as_str)
                .map(|link| vec![Value::String(link.to_string())])
        })
        .ok_or_else(|| invalid("board_text", "the text sketch did not return its text link"))?;
    run("sketch.finish", json!({}))?;
    run(
        "solid.extrude",
        json!({
            "sketch": sketch_ref,
            "profiles": {"type": "text_regions", "links": links},
            "distance": 1.0,
            "direction": "negative",
            "operation": "cut",
            "targets": [board],
            "name": "Engrave board text",
        }),
    )
}

/// Builds one breakout-board support body from its row and tab offsets.
fn build_mount_support(
    body: &str,
    holes: u32,
    row_len: f64,
    x_shift: f64,
    y_shift: f64,
    preview: bool,
) -> Result<(), PluginError> {
    brick_up(
        body,
        [BRICK_SIZE / 2.0, BRICK_SIZE / 2.0, BRICK_HEIGHT / 2.0],
        preview,
    )?;
    pattern(body, &[Repeat::bricks(Y, holes)])?;

    let mut tools = Vec::new();
    if y_shift > 0.0 {
        let flange = format!("{body}__flange");
        run(
            "solid.box",
            json!({
                "length": y_shift,
                "width": row_len,
                "height": BRICK_HEIGHT,
                "center": [-y_shift / 2.0, row_len / 2.0, BRICK_HEIGHT / 2.0],
                "body_name": flange,
            }),
        )?;
        tools.push(flange);
    }
    if x_shift > 0.0 {
        for (suffix, y_center) in [
            ("__block_start", x_shift / 2.0),
            ("__block_end", row_len - x_shift / 2.0),
        ] {
            let block = format!("{body}{suffix}");
            run(
                "solid.box",
                json!({
                    "length": MOUNT_CORNER,
                    "width": x_shift,
                    "height": BRICK_HEIGHT,
                    "center": [-y_shift - MOUNT_CORNER / 2.0, y_center, BRICK_HEIGHT / 2.0],
                    "body_name": block,
                }),
            )?;
            tools.push(block);
        }
    }

    for (end, suffix) in [("start", "__lip_start"), ("end", "__lip_end")] {
        let (angle, right_y) = if end == "start" {
            ("90 deg", x_shift)
        } else {
            ("180 deg", row_len - x_shift)
        };
        for (layer, z_base) in [("bottom", 0.0_f64), ("top", BRICK_HEIGHT - MOUNT_LIP)] {
            let lip = format!("{body}{suffix}_{layer}");
            run(
                "solid.wedge",
                json!({
                    "length": MOUNT_CORNER,
                    "width": MOUNT_CORNER,
                    "height": MOUNT_LIP,
                    "top_x_min": 0.0,
                    "top_x_max": 0.0,
                    "top_z_min": 0.0,
                    "top_z_max": MOUNT_LIP,
                    "body_name": lip,
                }),
            )?;
            run(
                "solid.move",
                json!({"bodies": [lip], "axis": Z, "angle": angle, "origin": [0.0, 0.0, 0.0]}),
            )?;
            run(
                "solid.move",
                json!({"bodies": [lip], "translate": [-y_shift, right_y, z_base]}),
            )?;
            tools.push(lip);
        }
    }

    let tool_refs: Vec<&str> = tools.iter().map(String::as_str).collect();
    if !tool_refs.is_empty() {
        join(body, &tool_refs)?;
    }
    if !preview {
        graduations(body, row_len, x_shift, y_shift)?;
    }
    let centre_x = (-y_shift - MOUNT_CORNER + BRICK_SIZE) / 2.0;
    run(
        "solid.move",
        json!({"bodies": [body], "translate": [-centre_x, 0.0, 0.0]}),
    )?;
    Ok(())
}

/// Cuts the 1 mm graduation grooves on the mount's four sides: along the two long sides (X
/// faces) and the two ends (Y faces). The grooves are identical, 0.4 mm wide and deep and
/// 2.4 mm tall, centred in the brick's 4 mm.
fn graduations(body: &str, row_len: f64, x_shift: f64, y_shift: f64) -> Result<(), PluginError> {
    let height = BRICK_HEIGHT;
    let depth = 2.0 * MOUNT_TICK_DEPTH;
    // The grooves mark the two tab offsets: `x_shift` grooves on the long sides, starting 1 mm
    // from each end, and `y_shift` grooves on the ends, starting 2 mm from the outer edge.
    let side_count = x_shift.round() as u32;
    let end_count = y_shift.round() as u32;
    let x_min = -y_shift - MOUNT_CORNER;

    if side_count > 0 {
        let start_y = MOUNT_TICK_PITCH;
        let far_y = row_len - side_count as f64;
        for (face, x) in [("plus", BRICK_SIZE), ("minus", x_min)] {
            for (end, first_y) in [("start", start_y), ("end", far_y)] {
                let cutters = tick_cutters(
                    body,
                    &format!("__tick_side_{face}_{end}"),
                    [x, first_y, height / 2.0],
                    [depth, MOUNT_TICK_WIDTH, MOUNT_TICK_HEIGHT],
                    Y,
                    side_count,
                )?;
                cut(body, &cutters)?;
            }
        }
    }

    if end_count > 0 {
        let first_x = x_min + MOUNT_TICK_WIDTH_OFFSET;
        for (end, y) in [("front", 0.0), ("back", row_len)] {
            let cutters = tick_cutters(
                body,
                &format!("__tick_end_{end}"),
                [first_x, y, height / 2.0],
                [MOUNT_TICK_WIDTH, depth, MOUNT_TICK_HEIGHT],
                X,
                end_count,
            )?;
            cut(body, &cutters)?;
        }
    }

    Ok(())
}

/// Creates one graduation cutter centred at `first` and patterns it `count` times along `dir`.
fn tick_cutters(
    body: &str,
    suffix: &str,
    first: [f64; 3],
    size: [f64; 3],
    dir: [f64; 3],
    count: u32,
) -> Result<Vec<String>, PluginError> {
    let cutter = format!("{body}{suffix}");
    run(
        "solid.box",
        json!({
            "length": size[0],
            "width": size[1],
            "height": size[2],
            "center": first,
            "body_name": cutter,
        }),
    )?;
    let mut names = vec![cutter.clone()];
    if count > 1 {
        let result = reply(
            "solid.pattern.rectangular",
            json!({
                "bodies": [cutter],
                "join": false,
                "dir1": dir,
                "count1": count,
                "spacing1": MOUNT_TICK_PITCH,
                "body_name_template": format!("{cutter}_{{i}}"),
            }),
        )?;
        if let Some(list) = result.get("created_bodies").and_then(Value::as_array) {
            for name in list.iter().filter_map(Value::as_str) {
                names.push(name.to_string());
            }
        }
    }
    Ok(names)
}

/// Cuts every cutter in `tools` out of `body`, in one boolean.
fn cut(body: &str, tools: &[String]) -> Result<(), PluginError> {
    if tools.is_empty() {
        return Ok(());
    }
    run(
        "solid.combine",
        json!({
            "target": body,
            "tools": tools,
            "operation": "cut",
            "keep_tools": false,
        }),
    )
}

// --- Command helpers ----------------------------------------------------------------------

/// Runs a command and ignores its reply.
fn run(command: &str, params: Value) -> Result<(), PluginError> {
    commands::run(command, &params.to_string())?;
    Ok(())
}

/// Runs a command and reads its JSON reply.
fn reply(command: &str, params: Value) -> Result<Value, PluginError> {
    let text = commands::run(command, &params.to_string())?;
    serde_json::from_str(&text).map_err(|e| invalid(command, e))
}

/// Joins `tools` into `target`.
fn join(target: &str, tools: &[&str]) -> Result<(), PluginError> {
    run(
        "solid.combine",
        json!({
            "target": target,
            "tools": tools,
            "operation": "join",
            "keep_tools": false,
        }),
    )
}

/// Puts the finished body in its own component and builds the entry's reply.
fn finish(
    family: &str,
    size: Vec<u32>,
    bricks: u32,
    preview: bool,
    body: &str,
    place: bool,
) -> Result<String, PluginError> {
    let offset = into_component(
        body,
        Settle {
            place,
            align_y: true,
            ground_z: true,
        },
    )?;
    Ok(json!({
        "family": family,
        "size": size,
        "bricks": bricks,
        "preview": preview,
        "body": body,
        "component": body,
        "offset": offset,
    })
    .to_string())
}

/// One direction of a rectangular pattern.
struct Repeat {
    dir: [f64; 3],
    count: u32,
    spacing: f64,
}

impl Repeat {
    fn bricks(dir: [f64; 3], count: u32) -> Self {
        Self {
            dir,
            count,
            spacing: BRICK_SIZE,
        }
    }
}

/// Repeats `body` along one or two directions, joining the copies into it. A direction with a
/// count of one is skipped, so a plain brick or block is left as it is.
fn pattern(body: &str, steps: &[Repeat]) -> Result<(), PluginError> {
    let mut params = json!({"bodies": [body], "join": true});
    let mut count = 0u32;
    for step in steps.iter().filter(|step| step.count > 1) {
        count += 1;
        params[format!("dir{count}").as_str()] = json!(step.dir);
        params[format!("count{count}").as_str()] = json!(step.count);
        params[format!("spacing{count}").as_str()] = json!(step.spacing);
    }
    if count > 0 {
        run("solid.pattern.rectangular", params)?;
    }
    Ok(())
}

// --- Cell layouts -------------------------------------------------------------------------
//
// A cell is one brick. Cells are listed as integer (x, y, z) steps of one brick pitch from a
// reference cell; the part is then centred on the origin. The plan is XY and Z points up; every
// hole points up. The shapes follow the reference pictures: a foot on the floor, walls up in Z.

/// C: a full grid, length along Y, width along X, height along Z (height counts layers).
fn cube_cells(length: u32, width: u32, height: u32) -> Vec<(i64, i64, i64)> {
    let mut cells = Vec::new();
    for z in 0..height as i64 {
        for x in 0..width as i64 {
            for y in 0..length as i64 {
                cells.push((x, y, z));
            }
        }
    }
    cells
}

/// LF: a flat L in the XY plane. A foot of `length` bricks along Y, then a branch of `width`
/// bricks along X from its end.
fn lf_cells(length: u32, width: u32) -> Vec<(i64, i64, i64)> {
    let mut cells = Vec::new();
    for y in 0..length as i64 {
        cells.push((0, y, 0));
    }
    for x in 1..width as i64 {
        cells.push((x, length as i64 - 1, 0));
    }
    cells
}

/// The smallest and largest cell index on each axis.
struct Bounds {
    min: [i64; 3],
    max: [i64; 3],
}

impl Bounds {
    fn of(cells: &[(i64, i64, i64)]) -> Self {
        let mut min = [i64::MAX; 3];
        let mut max = [i64::MIN; 3];
        for &(x, y, z) in cells {
            min[0] = min[0].min(x);
            min[1] = min[1].min(y);
            min[2] = min[2].min(z);
            max[0] = max[0].max(x);
            max[1] = max[1].max(y);
            max[2] = max[2].max(z);
        }
        Self { min, max }
    }

    /// The part's centre in mm.
    fn centre(&self) -> [f64; 3] {
        [
            (self.min[0] + self.max[0]) as f64 / 2.0 * BRICK_SIZE,
            (self.min[1] + self.max[1]) as f64 / 2.0 * BRICK_SIZE,
            (self.min[2] + self.max[2]) as f64 / 2.0 * BRICK_HEIGHT,
        ]
    }
}

/// The cells grouped by layer (Z), identical consecutive layers merged into one group that is
/// repeated up Z. Each group is `(z of its first layer, number of layers, plan)`.
fn group_layers(cells: &[(i64, i64, i64)]) -> Vec<(i64, u32, Vec<(i64, i64)>)> {
    use std::collections::BTreeMap;

    let mut by_z: BTreeMap<i64, Vec<(i64, i64)>> = BTreeMap::new();
    for &(x, y, z) in cells {
        by_z.entry(z).or_default().push((x, y));
    }

    let mut groups: Vec<(i64, u32, Vec<(i64, i64)>)> = Vec::new();
    for (z, mut plan) in by_z {
        plan.sort_unstable();
        plan.dedup();
        match groups.last_mut() {
            Some((_, count, last)) if *last == plan => *count += 1,
            _ => groups.push((z, 1, plan)),
        }
    }
    groups
}

/// Builds C and LF, whose cells are all standard bricks: each layer is split into rectangles,
/// each rectangle is one brick repeated across X and Y, identical layers are repeated up Z, and
/// everything is joined into one body. In a live preview (`plugin.preview` answers true) the
/// holes and chamfers are left out: the shape is the same, so it redraws in a fraction of time.
fn make_cells(
    family: &str,
    mut cells: Vec<(i64, i64, i64)>,
    dims: String,
    size: Vec<u32>,
    place: bool,
) -> Result<String, PluginError> {
    cells.sort_unstable();
    cells.dedup();
    if cells.is_empty() {
        return Err(invalid("size", "the part has no bricks"));
    }
    let body = unique_body_name(family, &dims)?;
    let preview = is_preview()?;
    let centre = Bounds::of(&cells).centre();
    let bricks = cells.len() as u32;

    let layers = group_layers(&cells);
    let mut built: Vec<String> = Vec::new();
    for (index, (z, count, plan)) in layers.iter().enumerate() {
        let layer = if index == 0 {
            body.clone()
        } else {
            format!("{body}__layer{index}")
        };
        build_layer(&layer, plan, *z, centre, preview)?;
        if *count > 1 {
            pattern(
                &layer,
                &[Repeat {
                    dir: Z,
                    count: *count,
                    spacing: BRICK_HEIGHT,
                }],
            )?;
        }
        built.push(layer);
    }

    let tools: Vec<&str> = built.iter().skip(1).map(String::as_str).collect();
    if !tools.is_empty() {
        join(&body, &tools)?;
    }
    finish(family, size, bricks, preview, &body, place)
}

/// Builds one layer: each rectangle is one brick repeated along Y and X, then the rectangles are
/// joined into `name`.
fn build_layer(
    name: &str,
    plan: &[(i64, i64)],
    z: i64,
    centre: [f64; 3],
    preview: bool,
) -> Result<(), PluginError> {
    let rects = rectangles(plan);
    let mut parts: Vec<String> = Vec::new();
    for (index, &(x, y, width, height)) in rects.iter().enumerate() {
        let part = if index == 0 {
            name.to_string()
        } else {
            format!("{name}__rect{index}")
        };
        let base = [
            x as f64 * BRICK_SIZE - centre[0],
            y as f64 * BRICK_SIZE - centre[1],
            z as f64 * BRICK_HEIGHT - centre[2],
        ];
        brick_up(&part, base, preview)?;
        pattern(
            &part,
            &[
                Repeat::bricks(Y, height as u32),
                Repeat::bricks(X, width as u32),
            ],
        )?;
        parts.push(part);
    }

    let tools: Vec<&str> = parts.iter().map(String::as_str).collect();
    if let Some((first, rest)) = tools.split_first() {
        if !rest.is_empty() {
            join(first, rest)?;
        }
    }
    Ok(())
}

/// The cells of a layer split into rectangles of contiguous cells: a run on a row, extended down
/// while the next row has exactly the same run. A full plate is one rectangle; an L is two.
fn rectangles(plan: &[(i64, i64)]) -> Vec<(i64, i64, i64, i64)> {
    use std::collections::BTreeMap;

    let mut rows: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    for &(x, y) in plan {
        rows.entry(y).or_default().push(x);
    }

    // (x, y, width, height) in cells; `previous` keeps the last row's runs and their rectangle.
    let mut rectangles: Vec<(i64, i64, i64, i64)> = Vec::new();
    let mut previous: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    for (y, mut xs) in rows {
        xs.sort_unstable();
        xs.dedup();

        let mut current = BTreeMap::new();
        for (start, len) in runs(&xs) {
            let index = match previous.get(&(start, len)) {
                Some(&index) => {
                    rectangles[index].3 += 1;
                    index
                }
                None => {
                    rectangles.push((start, y, len, 1));
                    rectangles.len() - 1
                }
            };
            current.insert((start, len), index);
        }
        previous = current;
    }
    rectangles
}

/// The maximal runs of consecutive values: `[0, 1, 2, 5]` gives `[(0, 3), (5, 1)]`.
fn runs(xs: &[i64]) -> Vec<(i64, i64)> {
    let mut runs = Vec::new();
    let Some((&first, rest)) = xs.split_first() else {
        return runs;
    };
    let mut start = first;
    let mut len = 1i64;
    for &x in rest {
        if x == start + len {
            len += 1;
        } else {
            runs.push((start, len));
            start = x;
            len = 1;
        }
    }
    runs.push((start, len));
    runs
}

// --- Vertical parts -----------------------------------------------------------------------

/// Builds L, S and U: a foot on the floor, a wall of turned bricks at its end, and, for S and U,
/// a return in the air on a second junction block. S puts the return on the far side of the wall,
/// U on the foot's side.
///
/// `length` is the foot along Y, `width` the bricks across X, `height` the wall courses (turned
/// bricks, 8 mm each) and `top` carries the return's bricks along Y. The foot and return are
/// standard bricks with holes up; the wall bricks are turned 90° so their holes point along Y;
/// the junction blocks are 8 x 4 x 4 mm with the same chamfers as the bricks. `size` is the reply
/// size, in length x width x (depth x) height order.
fn make_vertical(
    family: &str,
    length: u32,
    width: u32,
    height: u32,
    top: Top,
    size: Vec<u32>,
    place: bool,
) -> Result<String, PluginError> {
    let dims = size
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join("x");
    let body = unique_body_name(family, &dims)?;
    let preview = is_preview()?;

    let l = length as f64;
    let w = width as f64;
    let h = height as f64;
    let depth = match top {
        Top::None => 0,
        Top::Far(d) | Top::Near(d) => d,
    };
    let foot_end = BRICK_SIZE * l;
    let wall_far = foot_end + BRICK_HEIGHT;
    let top_bottom = BRICK_HEIGHT + BRICK_SIZE * h;
    let (return_min, return_max) = match top {
        Top::None => (wall_far, wall_far),
        Top::Far(_) => (wall_far, wall_far + BRICK_SIZE * depth as f64),
        Top::Near(_) => (foot_end - BRICK_SIZE * depth as f64, foot_end),
    };
    let y_min = 0.0_f64.min(return_min);
    let y_max = wall_far.max(return_max);
    let z_max = if depth == 0 {
        top_bottom
    } else {
        top_bottom + BRICK_HEIGHT
    };
    let cx = BRICK_SIZE * w / 2.0;
    let cy = (y_min + y_max) / 2.0;
    let cz = z_max / 2.0;
    let at = |x: f64, y: f64, z: f64| [x - cx, y - cy, z - cz];
    let half = BRICK_SIZE / 2.0;
    let half_height = BRICK_HEIGHT / 2.0;

    // Foot: standard bricks with holes up, along Y then across X.
    brick_up(&body, at(half, half, half_height), preview)?;
    pattern(
        &body,
        &[Repeat::bricks(Y, length), Repeat::bricks(X, width)],
    )?;

    // Bottom junction block under the wall.
    let blocks = format!("{body}__blocks");
    corner_block(
        &blocks,
        at(half, foot_end + half_height, half_height),
        preview,
    )?;
    pattern(&blocks, &[Repeat::bricks(X, width)])?;

    // Wall: turned bricks, holes along Y, one course every 8 mm.
    let wall = format!("{body}__wall");
    wall_brick(
        &wall,
        at(half, foot_end + half_height, BRICK_HEIGHT + half),
        preview,
    )?;
    pattern(
        &wall,
        &[Repeat::bricks(Z, height), Repeat::bricks(X, width)],
    )?;

    let top_block = format!("{body}__top");
    let ret = format!("{body}__return");
    let mut tools = vec![blocks.as_str(), wall.as_str()];
    if depth > 0 {
        // Top junction block above the wall, then the return on top of it.
        corner_block(
            &top_block,
            at(half, foot_end + half_height, top_bottom + half_height),
            preview,
        )?;
        pattern(&top_block, &[Repeat::bricks(X, width)])?;
        tools.push(top_block.as_str());

        brick_up(
            &ret,
            at(half, return_min + half, top_bottom + half_height),
            preview,
        )?;
        pattern(&ret, &[Repeat::bricks(Y, depth), Repeat::bricks(X, width)])?;
        tools.push(ret.as_str());
    }
    join(&body, &tools)?;

    let bricks = width * (length + depth + height);
    finish(family, size, bricks, preview, &body, place)
}

// --- Twist parts --------------------------------------------------------------------------

/// Which way an arm of a twist strip runs in the plan (XY).
#[derive(Clone, Copy)]
enum Arm {
    AlongY,
    AlongX,
}

/// Builds one arm of a twist strip as a single body: `length` bricks at an 8 mm pitch, the first a
/// flat brick (hole up) centred at `(bx, by)`, then alternating flat and stood-up bricks. Along Y
/// the stood-up bricks are turned about Y (hole along X) and sit 2 mm towards +X; along X they are
/// turned about X (hole along Y) and sit 2 mm towards +Y. A flat brick and the stood-up brick after
/// it form a touching pair, and the pairs touch end to end, so a pattern of pairs joins the whole
/// arm into one body.
fn twist_arm(
    body: &str,
    length: u32,
    bx: f64,
    by: f64,
    along: Arm,
    preview: bool,
) -> Result<(), PluginError> {
    let flat_z = -BRICK_HEIGHT / 2.0;
    let off = BRICK_HEIGHT / 2.0;
    let pairs = length / 2;

    // The centre of the brick `i` steps along the arm, on the flat plane (hole up) or stood up
    // (2 mm towards +X along Y, towards +Y along X).
    let at = |i: f64, up: bool| -> [f64; 3] {
        let shift = if up { off } else { 0.0 };
        let z = if up { 0.0 } else { flat_z };
        match along {
            Arm::AlongY => [bx + shift, by + i * BRICK_SIZE, z],
            Arm::AlongX => [bx + i * BRICK_SIZE, by + shift, z],
        }
    };
    let dir = match along {
        Arm::AlongY => Y,
        Arm::AlongX => X,
    };

    if pairs > 0 {
        // First pair: a flat brick and the stood-up brick after it, joined.
        brick_up(body, at(0.0, false), preview)?;
        let up = format!("{body}__up");
        match along {
            Arm::AlongY => upright_brick(&up, at(1.0, true), preview)?,
            Arm::AlongX => wall_brick(&up, at(1.0, true), preview)?,
        }
        join(body, &[up.as_str()])?;

        // Repeat the pair along the arm (16 mm long each, so the copies touch and merge).
        pattern(
            body,
            &[Repeat {
                dir,
                count: pairs,
                spacing: BRICK_SIZE * 2.0,
            }],
        )?;
    }

    // An odd length ends on a flat brick after the pairs.
    if length % 2 == 1 {
        let last = at((length - 1) as f64, false);
        if pairs == 0 {
            brick_up(body, last, preview)?;
        } else {
            let extra = format!("{body}__last");
            brick_up(&extra, last, preview)?;
            join(body, &[extra.as_str()])?;
        }
    }
    Ok(())
}

/// Builds T (Twist): one straight arm of `length` bricks along Y, centred on the origin.
fn make_twist(family: &str, length: u32, place: bool) -> Result<String, PluginError> {
    let dims = length.to_string();
    let body = unique_body_name(family, &dims)?;
    let preview = is_preview()?;
    let cy = (length as f64 - 1.0) * BRICK_SIZE / 2.0;
    twist_arm(&body, length, 0.0, -cy, Arm::AlongY, preview)?;
    finish(family, vec![length], length, preview, &body, place)
}

/// Builds TC (Twist Corner): a `length`-brick arm along Y and a `width`-brick arm along X that share
/// the corner flat brick, so the strip turns 90° in the plan. The stood-up bricks lean towards the
/// inside of the corner (+X on the Y arm, +Y on the X arm), as the hand-built TC-5-3 example. The
/// corner brick is built by both arms; the union merges the two copies. Centred on the origin.
fn make_twist_corner(
    family: &str,
    length: u32,
    width: u32,
    place: bool,
) -> Result<String, PluginError> {
    let dims = format!("{length}x{width}");
    let body = unique_body_name(family, &dims)?;
    let preview = is_preview()?;

    // The shared corner (slot 0 of both arms) sits so the whole L is centred on the origin.
    let bx = -((width as f64 - 1.0) * BRICK_SIZE / 2.0);
    let by = -((length as f64 - 1.0) * BRICK_SIZE / 2.0);

    twist_arm(&body, length, bx, by, Arm::AlongY, preview)?;
    let arm_x = format!("{body}__x");
    twist_arm(&arm_x, width, bx, by, Arm::AlongX, preview)?;
    join(&body, &[arm_x.as_str()])?;

    let bricks = length + width - 1;
    finish(family, vec![length, width], bricks, preview, &body, place)
}

// --- Attach --------------------------------------------------------------------------------
//
// The `attach` entry holds the fasteners (screws and nuts) and the pieces that lock HackBricks
// together (clips and lockers), picked from `type`. Screws get a modelled trapezoidal thread down
// the rod; nuts get the same thread inside their hole, so a screw and a nut mate.

/// The `attach` entry: picks the screw, nut, clip or locker from its `type`.
fn make_attach(params: &Value) -> Result<String, PluginError> {
    let place = flag(params, "place_beside", true)?;
    let kind = params
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("screw_easy")
        .to_ascii_lowercase();
    if is_preview()? {
        return make_attach_preview(params, &kind, place);
    }
    match kind.as_str() {
        "screw_easy" => {
            let length = count_range(params, "length", 3, 2, 8)?;
            let smooth_length = smooth_shank_length(params, length)?;
            make_screw_part(length, smooth_length, "screw_easy", place)
        }
        "screw_slot" => {
            let length = count_range(params, "length", 3, 2, 8)?;
            let smooth_length = smooth_shank_length(params, length)?;
            make_screw_part(length, smooth_length, "screw_slot", place)
        }
        "nut_easy" => make_nut(
            "nut_easy",
            flag(params, "strong", false)?,
            count_range(params, "height", 1, 1, 10)?,
            place,
        ),
        "nut_hex" => make_nut(
            "nut_hex",
            flag(params, "strong", false)?,
            count_range(params, "height", 1, 1, 10)?,
            place,
        ),
        "clip_a" => make_clip_piece(
            count_range(params, "length", 3, 2, 8)?,
            &CLIP_A,
            "Clip A",
            "clip_a",
            false,
            flag(params, "easy", true)?,
            flag(params, "length_compensation", true)?,
            place,
        ),
        "clip" => make_clip_piece(
            count_range(params, "length", 3, 2, 8)?,
            &CLIP_X,
            "Clip",
            "clip",
            false,
            false,
            flag(params, "length_compensation", true)?,
            place,
        ),
        "locker" => {
            let length = count_range(params, "length", 3, 2, 8)?;
            make_locker(length, flag(params, "strong", false)?, place)
        }
        "clip_m4" => make_clip_piece(
            count_range(params, "length", 3, 2, 8)?,
            &CLIP_A,
            "Clip M4",
            "clip_m4",
            true,
            false,
            flag(params, "length_compensation", true)?,
            place,
        ),
        _ => Err(invalid("type", format!("no attach type `{kind}`"))),
    }
}

/// Builds a quick silhouette for the Attach dialog without threads or boolean details.
fn make_attach_preview(params: &Value, kind: &str, place: bool) -> Result<String, PluginError> {
    match kind {
        "screw_easy" | "screw_slot" => {
            let length = count_range(params, "length", 3, 2, 8)?;
            let smooth_length = smooth_shank_length(params, length)?;
            let rod_len = SCREW_END * length as f64 - SCREW_HEAD_CONE;
            let head_height = if kind == "screw_slot" {
                SLOT_HEAD_HEIGHT
            } else {
                EASY_HEAD_HEIGHT
            };
            let total = head_height + rod_len;
            let family = if kind == "screw_slot" {
                "Screw slot"
            } else {
                "Screw easy"
            };
            let dimensions = if smooth_length > 0.0 {
                format!("{length} s{}", millimetres(smooth_length))
            } else {
                length.to_string()
            };
            let body = unique_body_name(family, &dimensions)?;
            let head = format!("{body}__preview_head");
            let rod_base_z = -total / 2.0 + head_height;
            run(
                "solid.cylinder",
                json!({
                    "radius": SCREW_RADIUS,
                    "height": rod_len - smooth_length,
                    "base": [0.0, 0.0, rod_base_z + smooth_length],
                    "axis": "Z",
                    "body_name": body,
                }),
            )?;
            if smooth_length > 0.0 {
                let smooth = format!("{body}__preview_smooth");
                run(
                    "solid.cylinder",
                    json!({
                        "radius": SCREW_RADIUS + PREVIEW_SMOOTH_RADIUS_BONUS,
                        "height": smooth_length,
                        "base": [0.0, 0.0, rod_base_z],
                        "axis": "Z",
                        "body_name": smooth,
                    }),
                )?;
                join(&body, &[smooth.as_str()])?;
            }
            run(
                "solid.cylinder",
                json!({
                    "radius": COLLAR_RADIUS,
                    "height": head_height,
                    "base": [0.0, 0.0, -total / 2.0],
                    "axis": "Z",
                    "body_name": head,
                }),
            )?;
            join(&body, &[head.as_str()])?;
            let offset = finish_attach_preview(&body, place)?;
            Ok(json!({
                "type": kind,
                "length": length,
                "body": body,
                "component": body,
                "offset": offset,
            })
            .to_string())
        }
        "nut_easy" | "nut_hex" => {
            let strong = flag(params, "strong", false)?;
            let height = count_range(params, "height", 1, 1, 10)?;
            let tall = NUT_HEIGHT * height as f64;
            let base = if kind == "nut_hex" { "hex" } else { "easy" };
            let mut dims = base.to_string();
            if strong {
                dims.push_str(" strong");
            }
            if height > 1 {
                dims.push_str(&format!(" h{height}"));
            }
            let body = unique_body_name("Nut", &dims)?;
            if kind == "nut_hex" {
                run(
                    "solid.box",
                    json!({
                        "length": HEX_ACROSS_FLATS,
                        "width": HEX_ACROSS_FLATS,
                        "height": tall,
                        "center": [0.0, 0.0, 0.0],
                        "body_name": body,
                    }),
                )?;
            } else {
                run(
                    "solid.cylinder",
                    json!({
                        "radius": 5.5,
                        "height": tall,
                        "base": [0.0, 0.0, -tall / 2.0],
                        "axis": "Z",
                        "body_name": body,
                    }),
                )?;
            }
            let offset = finish_attach_preview(&body, place)?;
            Ok(json!({
                "type": kind,
                "strong": strong,
                "height": height,
                "height_mm": tall,
                "body": body,
                "component": body,
                "offset": offset,
            })
            .to_string())
        }
        "clip_a" | "clip" | "clip_m4" => {
            let length = count_range(params, "length", 3, 2, 8)?;
            let easy = kind == "clip_a" && flag(params, "easy", true)?;
            let length_compensation = flag(params, "length_compensation", true)?;
            let compensation = if length_compensation {
                0.1 * length.saturating_sub(2) as f64
            } else {
                0.0
            };
            let (spec, family) = match kind {
                "clip" => (&CLIP_X, "Clip"),
                "clip_m4" => (&CLIP_A, "Clip M4"),
                _ => (&CLIP_A, "Clip A"),
            };
            let spec = if easy {
                ClipSpec {
                    slot_bottom: spec.slot_bottom + 0.4,
                    slot_top: spec.slot_top + 0.4,
                    ..*spec
                }
            } else {
                *spec
            };
            let body = unique_body_name(family, &length.to_string())?;
            let clip_length = 4.0 * length as f64 + compensation;
            let max_radius = CLIP_R1.max(CLIP_R2).max(CLIP_R3).max(spec.right_radius);
            run(
                "solid.cylinder",
                json!({
                    "radius": max_radius,
                    "height": clip_length,
                    "base": [-clip_length / 2.0, 0.0, 0.0],
                    "axis": "X",
                    "body_name": body,
                }),
            )?;
            let thickness = format!("{body}__preview_thickness");
            run(
                "solid.box",
                json!({
                    "length": clip_length + 2.0,
                    "width": 2.0 * max_radius + 2.0,
                    "height": spec.thickness,
                    "center": [0.0, 0.0, 0.0],
                    "body_name": thickness,
                }),
            )?;
            run(
                "solid.combine",
                json!({
                    "target": body,
                    "tools": [thickness],
                    "operation": "intersect",
                    "keep_tools": false,
                }),
            )?;
            if kind == "clip_a" {
                let slot = format!("{body}__preview_slot");
                run(
                    "solid.box",
                    json!({
                        "length": clip_length - 1.5,
                        "width": spec.slot_top,
                        "height": spec.thickness + 2.0,
                        "center": [-clip_length / 2.0 + 1.6 + (clip_length - 1.5) / 2.0, 0.0, 0.0],
                        "body_name": slot,
                    }),
                )?;
                run(
                    "solid.combine",
                    json!({
                        "target": body,
                        "tools": [slot],
                        "operation": "cut",
                        "keep_tools": false,
                    }),
                )?;
            }
            let offset = finish_attach_preview(&body, place)?;
            let mut result = json!({
                "type": kind,
                "length": length,
                "body": body,
                "component": body,
                "offset": offset,
            });
            if kind == "clip_a" {
                result["easy"] = json!(easy);
            }
            if matches!(kind, "clip_a" | "clip" | "clip_m4") {
                result["length_compensation"] = json!(length_compensation);
            }
            Ok(result.to_string())
        }
        "locker" => {
            let length = count_range(params, "length", 3, 2, 8)?;
            let strong = flag(params, "strong", false)?;
            let height = 4.0 * length as f64 - 1.8;
            let dims = if strong {
                format!("{length} strong")
            } else {
                length.to_string()
            };
            let body = unique_body_name("Locker", &dims)?;
            run(
                "solid.cylinder",
                json!({
                    "radius": LOCKER_RADIUS,
                    "height": height,
                    "base": [0.0, 0.0, -height / 2.0],
                    "axis": "Z",
                    "body_name": body,
                }),
            )?;
            let (half_bottom, half_top) = if strong {
                (LOCKER_STRONG_HALF_BOTTOM, LOCKER_STRONG_HALF_TOP)
            } else {
                (LOCKER_HALF_BOTTOM, LOCKER_HALF_TOP)
            };
            cut_locker_profile(&body, height, half_bottom, half_top, false)?;
            let offset = finish_attach_preview(&body, place)?;
            Ok(json!({
                "type": kind,
                "length": length,
                "strong": strong,
                "body": body,
                "component": body,
                "offset": offset,
            })
            .to_string())
        }
        _ => Err(invalid("type", format!("no attach type `{kind}`"))),
    }
}

fn finish_attach_preview(body: &str, place: bool) -> Result<[f64; 2], PluginError> {
    into_component(
        body,
        Settle {
            place,
            align_y: false,
            ground_z: true,
        },
    )
}

/// Builds a locker: a vertical cylinder Ø 5.1 mm whose cross-section is a trapezoid that widens
/// upwards (1.8 mm at the bottom, 2.9 mm at the top), so the front and back stay round while the
/// two sides taper. `length` sets the height (4 × length − 1.8 mm). `strong` widens the taper
/// (2.0 mm at the bottom, 3.0 mm at the top) and cuts a 1.5 × 1.5 × 0.6 mm notch in the top
/// centre. Centred on the origin, placed in its own component.
fn make_locker(length: u32, strong: bool, place: bool) -> Result<String, PluginError> {
    let height = 4.0 * length as f64 - 1.8;
    let (half_bottom, half_top) = if strong {
        (LOCKER_STRONG_HALF_BOTTOM, LOCKER_STRONG_HALF_TOP)
    } else {
        (LOCKER_HALF_BOTTOM, LOCKER_HALF_TOP)
    };
    let dims = if strong {
        format!("{length} strong")
    } else {
        length.to_string()
    };
    let body = unique_body_name("Locker", &dims)?;

    run(
        "solid.cylinder",
        json!({
            "radius": LOCKER_RADIUS,
            "height": height,
            "base": [0.0, 0.0, -height / 2.0],
            "axis": "Z",
            "body_name": body,
        }),
    )?;

    cut_locker_profile(&body, height, half_bottom, half_top, strong)?;

    let offset = into_component(
        &body,
        Settle {
            place,
            align_y: false,
            ground_z: true,
        },
    )?;
    Ok(json!({
        "type": "locker",
        "length": length,
        "strong": strong,
        "body": body,
        "component": body,
        "offset": offset,
    })
    .to_string())
}

/// Cuts the two tapered flats of a locker and, for the strong version, its top notch.
fn cut_locker_profile(
    body: &str,
    height: f64,
    half_bottom: f64,
    half_top: f64,
    notch: bool,
) -> Result<(), PluginError> {
    let angle = (half_top - half_bottom).atan2(height).to_degrees();
    let mut tools = Vec::new();
    for (side, suffix) in [(1.0_f64, "__cut_plus"), (-1.0_f64, "__cut_minus")] {
        let tool = format!("{body}{suffix}");
        let inner = side * half_bottom;
        run(
            "solid.box",
            json!({
                "length": LOCKER_CUT_LENGTH,
                "width": LOCKER_CUT_WIDTH,
                "height": height + 2.0 * LOCKER_CUT_Z_PAD,
                "center": [inner + side * LOCKER_CUT_LENGTH / 2.0, 0.0, 0.0],
                "body_name": tool,
            }),
        )?;
        run(
            "solid.move",
            json!({
                "bodies": [tool],
                "axis": Y,
                "angle": format!("{} deg", side * angle),
                "origin": [inner, 0.0, -height / 2.0],
            }),
        )?;
        tools.push(tool);
    }
    run(
        "solid.combine",
        json!({
            "target": body,
            "tools": tools,
            "operation": "cut",
            "keep_tools": false,
        }),
    )?;

    if notch {
        let notch_body = format!("{body}__notch");
        run(
            "solid.box",
            json!({
                "length": LOCKER_NOTCH,
                "width": LOCKER_NOTCH,
                "height": LOCKER_NOTCH_DEPTH,
                "center": [0.0, 0.0, height / 2.0 - LOCKER_NOTCH_DEPTH / 2.0],
                "body_name": notch_body,
            }),
        )?;
        run(
            "solid.combine",
            json!({
                "target": body,
                "tools": [notch_body],
                "operation": "cut",
                "keep_tools": false,
            }),
        )?;
    }
    Ok(())
}

/// Builds a clip from one of the two specs: three coaxial frusta along X give the outer shape,
/// clipped to `spec.thickness` in Z, and a trapezoidal slot goes through that thickness, narrow at
/// the closed (-X) end and wider at the open (+X) end. `length` sets the overall length (4 ×
/// length mm), plus optional length compensation along X. `m4` cuts the Ø 3 → 3.6 mm hole along X
/// and its countersink at +X. Centred on the origin, placed in its own component.
fn make_clip_piece(
    length: u32,
    spec: &ClipSpec,
    family: &str,
    kind: &str,
    m4: bool,
    easy: bool,
    length_compensation: bool,
    place: bool,
) -> Result<String, PluginError> {
    let length_extra = if length_compensation {
        0.1 * length.saturating_sub(2) as f64
    } else {
        0.0
    };
    let h = 4.0 * length as f64 + length_extra;
    let body = unique_body_name(family, &length.to_string())?;

    // Three coaxial frusta along +X, joined into one body.
    let mid = format!("{body}__mid");
    let end = format!("{body}__end");
    cone(&body, [-h / 2.0, 0.0, 0.0], CLIP_R1, CLIP_R2, CLIP_END)?;
    cone(
        &mid,
        [-h / 2.0 + CLIP_END, 0.0, 0.0],
        CLIP_R2,
        CLIP_R3,
        h - 2.0 * CLIP_END,
    )?;
    cone(
        &end,
        [h / 2.0 - CLIP_END, 0.0, 0.0],
        CLIP_R3,
        spec.right_radius,
        CLIP_END,
    )?;
    join(&body, &[mid.as_str(), end.as_str()])?;

    // The frusta already give the X and Y extents; clip Z to the clip's thickness.
    let thickness = format!("{body}__thickness");
    run(
        "solid.box",
        json!({
            "length": h + 10.0,
            "width": 10.0,
            "height": spec.thickness,
            "center": [0.0, 0.0, 0.0],
            "body_name": thickness,
        }),
    )?;
    run(
        "solid.combine",
        json!({
            "target": body,
            "tools": [thickness],
            "operation": "intersect",
            "keep_tools": false,
        }),
    )?;

    // The slot: a trapezoid prism through Z, closed at -h/2 + 1.6, its sides tapering out to the
    // open +X end. Box A bounds x and z; the two turned boxes cut away the regions beyond
    // |y| = p(x), leaving the tapered slot.
    let x0 = -h / 2.0 + CLIP_SLOT_OFFSET;
    let run_x = h - 1.5;
    let easy_extra = if easy { 0.4 } else { 0.0 };
    let slot_extra = easy_extra;
    let half0 = (spec.slot_bottom + slot_extra) / 2.0;
    let half1 = (spec.slot_top + slot_extra) / 2.0;
    let beta = ((half1 - half0) / run_x).atan().to_degrees();
    let slot_height = spec.thickness + 2.0;
    let slot = format!("{body}__slot");
    run(
        "solid.box",
        json!({
            "length": run_x,
            "width": 4.0,
            "height": slot_height,
            "center": [x0 + run_x / 2.0, 0.0, 0.0],
            "body_name": slot,
        }),
    )?;
    let upper = format!("{body}__upper");
    run(
        "solid.box",
        json!({
            "length": CLIP_CUT_LENGTH,
            "width": 20.0,
            "height": slot_height,
            "center": [x0, half0 + 10.0, 0.0],
            "body_name": upper,
        }),
    )?;
    run(
        "solid.move",
        json!({
            "bodies": [upper],
            "axis": Z,
            "angle": format!("{beta} deg"),
            "origin": [x0, half0, 0.0],
        }),
    )?;
    let lower = format!("{body}__lower");
    run(
        "solid.box",
        json!({
            "length": CLIP_CUT_LENGTH,
            "width": 20.0,
            "height": slot_height,
            "center": [x0, -(half0 + 10.0), 0.0],
            "body_name": lower,
        }),
    )?;
    run(
        "solid.move",
        json!({
            "bodies": [lower],
            "axis": Z,
            "angle": format!("-{beta} deg"),
            "origin": [x0, -half0, 0.0],
        }),
    )?;
    run(
        "solid.combine",
        json!({
            "target": slot,
            "tools": [upper, lower],
            "operation": "cut",
            "keep_tools": false,
        }),
    )?;
    run(
        "solid.combine",
        json!({
            "target": body,
            "tools": [slot],
            "operation": "cut",
            "keep_tools": false,
        }),
    )?;

    // The M4 hole runs the whole length (a little past both ends) and the countersink opens the
    // +X face to 5.8 mm; cut both, so their union is removed.
    if m4 {
        let hole = format!("{body}__hole");
        cone(
            &hole,
            [-(h + 1.0) / 2.0, 0.0, 0.0],
            M4_HOLE_RADIUS,
            M4_HOLE_TOP,
            h + 1.0,
        )?;
        let fraise = format!("{body}__fraise");
        cone(
            &fraise,
            [h / 2.0 - M4_FRAISE_DEPTH, 0.0, 0.0],
            M4_FRAISE_RADIUS,
            M4_FRAISE_TOP,
            M4_FRAISE_DEPTH,
        )?;
        run(
            "solid.combine",
            json!({
                "target": body,
                "tools": [hole, fraise],
                "operation": "cut",
                "keep_tools": false,
            }),
        )?;
    }

    let offset = into_component(
        &body,
        Settle {
            place,
            align_y: false,
            ground_z: true,
        },
    )?;
    let mut result = json!({
        "type": kind,
        "length": length,
        "body": body,
        "component": body,
        "offset": offset,
    });
    if kind == "clip_a" {
        result["easy"] = json!(easy);
    }
    if matches!(kind, "clip_a" | "clip" | "clip_m4") {
        result["length_compensation"] = json!(length_compensation);
    }
    Ok(result.to_string())
}

/// One frustum of the clip along +X: `base` is the centre of the base circle, `height` runs along
/// +X from it.
fn cone(
    body: &str,
    base: [f64; 3],
    radius: f64,
    top_radius: f64,
    height: f64,
) -> Result<(), PluginError> {
    run(
        "solid.cone",
        json!({
            "radius": radius,
            "top_radius": top_radius,
            "height": height,
            "base": base,
            "axis": "X",
            "body_name": body,
        }),
    )
}

// --- Screws and nuts -----------------------------------------------------------------------
//
// Fasteners built for the `attach` entry: a slotted countersunk screw, an easy-head screw, a hex
// nut and an easy-head nut. Screws get a modelled trapezoidal thread down the rod; nuts get the
// same thread inside their hole, so a screw and a nut mate.

/// A screw's first smooth step has 2.5 mm of straight shank after the 1.5 mm head cone; later steps add 4 mm.
fn smooth_shank_length(params: &Value, length: u32) -> Result<f64, PluginError> {
    let rod_len = SCREW_END * length as f64 - SCREW_HEAD_CONE;
    let max_smooth_length = rod_len - 2.0 * SCREW_TIP - MIN_SCREW_THREAD_LENGTH;
    let max_steps = if max_smooth_length < FIRST_SMOOTH_SHANK_LENGTH {
        0
    } else {
        1 + ((max_smooth_length - FIRST_SMOOTH_SHANK_LENGTH) / SCREW_END).floor() as u32
    };
    let steps = count_range(params, "smooth_length", 0, 0, max_steps)?;
    Ok(if steps == 0 {
        0.0
    } else {
        FIRST_SMOOTH_SHANK_LENGTH + (steps - 1) as f64 * SCREW_END
    })
}

/// Builds a screw spanning `4 × length` mm from the head cone to the tip, with optional smooth shank
/// at the head and threads at the tip, centred on the origin in its own component.
fn make_screw_part(
    length: u32,
    smooth_length: f64,
    kind: &str,
    place: bool,
) -> Result<String, PluginError> {
    let rod_len = SCREW_END * length as f64 - SCREW_HEAD_CONE;
    let (family, head_height) = if kind == "screw_slot" {
        ("Screw slot", SLOT_HEAD_HEIGHT)
    } else {
        ("Screw easy", EASY_HEAD_HEIGHT)
    };
    let dimensions = if smooth_length > 0.0 {
        format!("{length} s{}", millimetres(smooth_length))
    } else {
        length.to_string()
    };
    let body = unique_body_name(family, &dimensions)?;

    // Start the thread against the head or smooth shank, with a small overlap so the join has no
    // visible unthreaded neck. Keep the plain lead-in only at the free end.
    let threaded_len = rod_len - smooth_length - SCREW_TIP + SCREW_THREAD_START_OVERLAP;
    let threaded_base = head_height + smooth_length - SCREW_THREAD_START_OVERLAP;
    run(
        "solid.cylinder",
        json!({
            "radius": SCREW_RADIUS,
            "height": threaded_len,
            "base": [0.0, 0.0, threaded_base],
            "axis": "Z",
            "body_name": body,
        }),
    )?;
    thread([SCREW_RADIUS, 0.0, threaded_base + threaded_len / 2.0], 0.0)?;
    let tip_core = format!("{body}__tip");
    run(
        "solid.cylinder",
        json!({
            "radius": SCREW_TIP_RADIUS,
            "height": SCREW_TIP,
            "base": [0.0, 0.0, head_height + rod_len - SCREW_TIP],
            "axis": "Z",
            "body_name": tip_core,
        }),
    )?;
    let mut cores = vec![tip_core];
    if smooth_length > 0.0 {
        let smooth_core = format!("{body}__smooth");
        run(
            "solid.cylinder",
            json!({
                "radius": SMOOTH_SHANK_RADIUS,
                "height": smooth_length,
                "base": [0.0, 0.0, head_height],
                "axis": "Z",
                "body_name": smooth_core,
            }),
        )?;
        cores.push(smooth_core);
    }
    let core_names: Vec<&str> = cores.iter().map(String::as_str).collect();
    join(&body, &core_names)?;

    // The head, built below the rod and joined to it.
    let head = format!("{body}__head");
    if kind == "screw_slot" {
        run(
            "solid.cone",
            json!({
                "radius": SLOT_HEAD_LARGE,
                "top_radius": SLOT_HEAD_SMALL,
                "height": SLOT_HEAD_HEIGHT,
                "base": [0.0, 0.0, 0.0],
                "axis": "Z",
                "body_name": head,
            }),
        )?;
        let slot = format!("{head}__slot");
        run(
            "solid.box",
            json!({
                "length": SLOT_WIDTH,
                "width": SLOT_LENGTH,
                "height": SLOT_DEPTH,
                "center": [0.0, 0.0, SLOT_DEPTH / 2.0],
                "body_name": slot,
            }),
        )?;
        run(
            "solid.combine",
            json!({
                "target": head,
                "tools": [slot],
                "operation": "cut",
                "keep_tools": false,
            }),
        )?;
    } else {
        easy_knob(&head, 0.0, EASY_KNOB_HEIGHT)?;
        let collar = format!("{head}__collar");
        run(
            "solid.cone",
            json!({
                "radius": COLLAR_RADIUS,
                "top_radius": COLLAR_TOP,
                "height": SLOT_HEAD_HEIGHT,
                "base": [0.0, 0.0, EASY_KNOB_HEIGHT - 0.5],
                "axis": "Z",
                "body_name": collar,
            }),
        )?;
        join(&head, &[collar.as_str()])?;
    }
    join(&body, &[head.as_str()])?;

    let total = head_height + rod_len;
    run(
        "solid.move",
        json!({
            "bodies": [body],
            "translate": [0.0, 0.0, -total / 2.0],
        }),
    )?;

    let offset = into_component(
        &body,
        Settle {
            place,
            align_y: false,
            ground_z: true,
        },
    )?;
    Ok(json!({
        "type": kind,
        "length": length,
        "body": body,
        "component": body,
        "offset": offset,
    })
    .to_string())
}

/// Builds a nut: a hex block across flats 8 or an easy-head knob, `height` steps of 4 mm tall
/// (4, 8, 12, 16 or 20 mm) and centred on the origin, with a threaded hole. Placed in its own
/// component.
fn make_nut(kind: &str, strong: bool, height: u32, place: bool) -> Result<String, PluginError> {
    let base = if kind == "nut_hex" { "hex" } else { "easy" };
    let mut dims = base.to_string();
    if strong {
        dims.push_str(" strong");
    }
    if height > 1 {
        dims.push_str(&format!(" h{height}"));
    }
    let body = unique_body_name("Nut", &dims)?;
    let tall = NUT_HEIGHT * height as f64;

    if kind == "nut_hex" {
        // A cylinder knocked down to a hexagon by three bands of width 8, 60° apart.
        run(
            "solid.cylinder",
            json!({
                "radius": HEX_STOCK_RADIUS,
                "height": tall,
                "base": [0.0, 0.0, -tall / 2.0],
                "axis": "Z",
                "body_name": body,
            }),
        )?;
        for (index, angle) in [0.0_f64, 60.0, 120.0].iter().enumerate() {
            let band = format!("{body}__band{index}");
            run(
                "solid.box",
                json!({
                    "length": 20.0,
                    "width": HEX_ACROSS_FLATS,
                    "height": tall,
                    "center": [0.0, 0.0, 0.0],
                    "body_name": band,
                }),
            )?;
            if *angle != 0.0 {
                run(
                    "solid.move",
                    json!({
                        "bodies": [band],
                        "axis": Z,
                        "angle": format!("{angle} deg"),
                        "origin": [0.0, 0.0, 0.0],
                    }),
                )?;
            }
            run(
                "solid.combine",
                json!({
                    "target": body,
                    "tools": [band],
                    "operation": "intersect",
                    "keep_tools": false,
                }),
            )?;
        }
    } else {
        easy_knob(&body, -tall / 2.0, tall)?;
    }

    // A through hole, then the thread cut into its wall.
    run(
        "solid.cylinder",
        json!({
            "radius": NUT_HOLE_RADIUS,
            "height": tall + 2.0,
            "base": [0.0, 0.0, -(tall + 2.0) / 2.0],
            "axis": "Z",
            "operation": "cut",
            "targets": [body],
        }),
    )?;
    let clearance = if strong {
        THREAD_CLEARANCE_STRONG
    } else {
        THREAD_CLEARANCE_EASY
    };
    thread([NUT_HOLE_RADIUS, 0.0, 0.0], clearance)?;
    // Lead-in chamfer on the top (+Z) entry of the nut hole.
    const NUT_CHAMFER: f64 = 0.5;
    run(
        "solid.cone",
        json!({
            "radius": NUT_HOLE_RADIUS,
            "top_radius": NUT_HOLE_RADIUS + NUT_CHAMFER,
            "height": NUT_CHAMFER,
            "base": [0.0, 0.0, tall / 2.0 - NUT_CHAMFER],
            "axis": "Z",
            "operation": "cut",
            "targets": [body],
        }),
    )?;

    let offset = into_component(
        &body,
        Settle {
            place,
            align_y: false,
            ground_z: true,
        },
    )?;
    Ok(json!({
        "type": kind,
        "strong": strong,
        "height": height,
        "height_mm": tall,
        "body": body,
        "component": body,
        "offset": offset,
    })
    .to_string())
}

/// Builds the easy-head knob: a hub Ø 8.2 with four Ø 3 lobes 3.98 mm out on the diagonals, so the
/// tips reach Ø ~11 and the notches stay at Ø 8.2. Extruded `height` from `z_base`, one body.
fn easy_knob(body: &str, z_base: f64, height: f64) -> Result<(), PluginError> {
    run(
        "solid.cylinder",
        json!({
            "radius": EASY_HUB_RADIUS,
            "height": height,
            "base": [0.0, 0.0, z_base],
            "axis": "Z",
            "body_name": body,
        }),
    )?;
    let mut lobes: Vec<String> = Vec::new();
    for (index, angle) in [45.0_f64, 135.0, 225.0, 315.0].iter().enumerate() {
        let a = angle.to_radians();
        let lobe = format!("{body}__lobe{index}");
        run(
            "solid.cylinder",
            json!({
                "radius": EASY_LOBE_RADIUS,
                "height": height,
                "base": [
                    EASY_LOBE_DISTANCE * a.cos(),
                    EASY_LOBE_DISTANCE * a.sin(),
                    z_base,
                ],
                "axis": "Z",
                "body_name": lobe,
            }),
        )?;
        lobes.push(lobe);
    }
    let tools: Vec<&str> = lobes.iter().map(String::as_str).collect();
    join(body, &tools)
}

/// Cuts a modelled trapezoidal thread into the cylindrical face at `face`; `clearance` moves the
/// profile away from the material for an FDM fit.
fn thread(face: [f64; 3], clearance: f64) -> Result<(), PluginError> {
    run(
        "solid.thread",
        json!({
            "face": face,
            "designation": THREAD,
            "modeled": true,
            "clearance": clearance,
        }),
    )
}

// --- Bricks and commands ------------------------------------------------------------------

/// Whether this run is a live preview of a dialog.
fn is_preview() -> Result<bool, PluginError> {
    let result = reply("plugin.preview", json!({}))?;
    result
        .get("preview")
        .and_then(Value::as_bool)
        .ok_or_else(|| {
            invalid(
                "plugin.preview",
                "reply is missing a boolean `preview` field",
            )
        })
}

/// Creates the standard brick centred at `b`: box, hourglass hole, and 45° chamfers on its twelve
/// outer edges. A preview uses a cylindrical hole and skips the chamfers.
fn brick_up(body: &str, b: [f64; 3], preview: bool) -> Result<(), PluginError> {
    run(
        "solid.box",
        json!({
            "length": BRICK_SIZE,
            "width": BRICK_SIZE,
            "height": BRICK_HEIGHT,
            "center": b,
            "body_name": body,
        }),
    )?;
    if preview {
        preview_hole(body, b)?;
    } else {
        hole(body, b)?;
        chamfer(body, b)?;
    }
    Ok(())
}

/// A fast, straight cylindrical hole for the brick preview.
fn preview_hole(body: &str, b: [f64; 3]) -> Result<(), PluginError> {
    run(
        "solid.cylinder",
        json!({
            "radius": 2.6,
            "height": BRICK_HEIGHT + 2.0,
            "base": [b[0], b[1], b[2] - BRICK_HEIGHT / 2.0 - 1.0],
            "axis": "Z",
            "operation": "cut",
            "targets": [body],
        }),
    )
}

/// The standard brick turned 90° about X, so its hole points along Y (the L, S and U walls).
fn wall_brick(body: &str, b: [f64; 3], preview: bool) -> Result<(), PluginError> {
    brick_up(body, b, preview)?;
    run(
        "solid.move",
        json!({
            "bodies": [body],
            "axis": X,
            "angle": "90 deg",
            "origin": b,
        }),
    )?;
    Ok(())
}

/// The standard brick turned 90° about Y, so its hole points along X (the stood-up T bricks). The
/// brick is built at `b`, then turned about its own centre, so it stays there.
fn upright_brick(body: &str, b: [f64; 3], preview: bool) -> Result<(), PluginError> {
    brick_up(body, b, preview)?;
    run(
        "solid.move",
        json!({
            "bodies": [body],
            "axis": Y,
            "angle": "90 deg",
            "origin": b,
        }),
    )?;
    Ok(())
}

/// The half-depth brick under or above an L, S or U wall: 8 x 4 x 4 mm, with the same 0.2 mm
/// chamfers on its twelve edges as the bricks.
fn corner_block(body: &str, b: [f64; 3], preview: bool) -> Result<(), PluginError> {
    const THICKNESS: f64 = BRICK_HEIGHT;
    run(
        "solid.box",
        json!({
            "length": BRICK_SIZE,
            "width": THICKNESS,
            "height": THICKNESS,
            "center": b,
            "body_name": body,
        }),
    )?;
    if !preview {
        let hx = BRICK_SIZE / 2.0;
        let hy = THICKNESS / 2.0;
        let hz = THICKNESS / 2.0;
        let e = |dx: f64, dy: f64, dz: f64| json!([b[0] + dx, b[1] + dy, b[2] + dz]);
        run(
            "solid.chamfer",
            json!({
                "body": body,
                "distance": CHAMFER_DISTANCE,
                "tangent_chain": false,
                "edges": [
                    e(0.0, hy, hz), e(0.0, -hy, hz), e(0.0, hy, -hz), e(0.0, -hy, -hz),
                    e(hx, 0.0, hz), e(-hx, 0.0, hz), e(hx, 0.0, -hz), e(-hx, 0.0, -hz),
                    e(hx, hy, 0.0), e(-hx, hy, 0.0), e(hx, -hy, 0.0), e(-hx, -hy, 0.0)
                ],
            }),
        )?;
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Settle {
    place: bool,
    align_y: bool,
    ground_z: bool,
}

/// Puts the finished body in its own component, so parts can be jointed to one another. With
/// `place` set the body is first moved clear of the other bodies along `axis`; with `align_y` set
/// its front edge (`min_y`) is aligned to Y=0; with `ground_z` set it is lifted so its lowest point
/// rests on Z=0. The horizontal offset it moved by is returned (`[0, 0]` when it stayed).
fn into_component(body: &str, opts: Settle) -> Result<[f64; 2], PluginError> {
    let offset = if opts.place || opts.align_y || opts.ground_z {
        settle(body, opts)?
    } else {
        [0.0, 0.0]
    };
    let moved = reply("component.from_bodies", json!({"bodies": [body]}))?;
    let made_component = moved
        .get("components")
        .and_then(Value::as_array)
        .is_some_and(|components| !components.is_empty());
    if !made_component {
        return Err(invalid(
            "component",
            "the new body was not made into a component",
        ));
    }
    Ok(offset)
}

/// Aligns the new body on Y=0 (`align_y`) and/or Z=0 (`ground_z`), then (when `place` is set)
/// moves it in 8 mm steps along +X until its bounding box overlaps no other body.
/// Boxes that only touch are clear. Refuses when 512 mm is still not enough. Returns the
/// horizontal offset.
fn settle(body: &str, opts: Settle) -> Result<[f64; 2], PluginError> {
    settle_bodies(&[body.to_string()], opts)
}

fn settle_bodies(bodies_to_place: &[String], opts: Settle) -> Result<[f64; 2], PluginError> {
    let document = reply(
        "document.inspect",
        json!({"bodies": true, "measure": true, "timeline": false}),
    )?;
    let Some(bodies) = document.get("bodies").and_then(Value::as_array) else {
        return Err(invalid(
            "placement",
            "document inspection is missing the bodies list",
        ));
    };
    let mut mine: Option<[f64; 6]> = None;
    let mut others: Vec<[f64; 6]> = Vec::new();
    let mut found_ours = Vec::new();
    let is_ours = |name: &str| bodies_to_place.iter().any(|body| body == name);
    for entry in bodies {
        let name = entry
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let ours = is_ours(name);
        let Some(bounds) = bounding_box(entry) else {
            if ours {
                return Err(invalid(
                    "placement",
                    format!("body `{name}` is missing its bounding box"),
                ));
            }
            if opts.place {
                return Err(invalid(
                    "placement",
                    format!("existing body `{name}` is missing its bounding box"),
                ));
            }
            continue;
        };
        if ours {
            found_ours.push(name.to_string());
            mine = Some(match mine {
                Some(current) => [
                    current[0].min(bounds[0]),
                    current[1].max(bounds[1]),
                    current[2].min(bounds[2]),
                    current[3].max(bounds[3]),
                    current[4].min(bounds[4]),
                    current[5].max(bounds[5]),
                ],
                None => bounds,
            });
        } else {
            others.push(bounds);
        }
    }
    if let Some(missing) = bodies_to_place
        .iter()
        .find(|body| !found_ours.iter().any(|found| found == *body))
    {
        return Err(invalid(
            "placement",
            format!("generated body `{missing}` was not found in document inspection"),
        ));
    }
    let Some(mine) = mine else {
        return Err(invalid(
            "placement",
            "could not measure the generated bodies",
        ));
    };

    // Align min_y to Y=0 and/or min_z to Z=0.
    let base_dy = if opts.align_y { -mine[2] } else { 0.0 };
    let dz = if opts.ground_z { -mine[4] } else { 0.0 };
    let base = [
        mine[0],
        mine[1],
        mine[2] + base_dy,
        mine[3] + base_dy,
        mine[4] + dz,
        mine[5] + dz,
    ];

    // Find the first free spot along +X, using the body where it will stand.
    let mut dx = 0.0;
    let dy = base_dy;
    if opts.place && !others.is_empty() {
        const STEP: f64 = 8.0;
        const MAX_STEPS: u32 = 64;
        let mut found = false;
        for step in 0..=MAX_STEPS {
            let candidate = STEP * step as f64;
            let shifted = [
                base[0] + candidate,
                base[1] + candidate,
                base[2],
                base[3],
                base[4],
                base[5],
            ];
            if !others.iter().any(|other| boxes_overlap(&shifted, other)) {
                dx += candidate;
                found = true;
                break;
            }
        }
        if !found {
            return Err(invalid(
                "place_beside",
                format!(
                    "no free spot within {} mm along +X; uncheck Placer à côté",
                    STEP * MAX_STEPS as f64
                ),
            ));
        }
    }

    if dx != 0.0 || dy != 0.0 || dz != 0.0 {
        run(
            "solid.move",
            json!({"bodies": bodies_to_place, "translate": [dx, dy, dz]}),
        )?;
    }
    Ok([dx, dy])
}

/// A body's bounding box as `[min_x, max_x, min_y, max_y, min_z, max_z]`.
fn bounding_box(entry: &Value) -> Option<[f64; 6]> {
    let bbox = entry.get("bbox")?;
    let min = bbox.get("min")?.as_array()?;
    let max = bbox.get("max")?.as_array()?;
    let at = |list: &Vec<Value>, index: usize| list.get(index)?.as_f64();
    Some([
        at(min, 0)?,
        at(max, 0)?,
        at(min, 1)?,
        at(max, 1)?,
        at(min, 2)?,
        at(max, 2)?,
    ])
}

/// Whether two boxes overlap; boxes that only touch are not overlapping.
fn boxes_overlap(a: &[f64; 6], b: &[f64; 6]) -> bool {
    a[0] < b[1] && a[1] > b[0] && a[2] < b[3] && a[3] > b[2] && a[4] < b[5] && a[5] > b[4]
}

/// The hourglass hole through the brick centred at `b`.
fn hole(body: &str, b: [f64; 3]) -> Result<(), PluginError> {
    run(
        "solid.cone",
        json!({
            "radius": 3.4,
            "top_radius": 2.6,
            "height": BRICK_HEIGHT / 2.0,
            "base": [b[0], b[1], b[2] - BRICK_HEIGHT / 2.0],
            "axis": "Z",
            "operation": "cut",
            "targets": [body],
        }),
    )?;
    run(
        "solid.cone",
        json!({
            "radius": 2.6,
            "top_radius": 3.4,
            "height": BRICK_HEIGHT / 2.0,
            "base": [b[0], b[1], b[2]],
            "axis": "Z",
            "operation": "cut",
            "targets": [body],
        }),
    )?;
    Ok(())
}

/// The twelve outer edges of the brick centred at `b`, picked at their midpoints and cut with
/// a 45° chamfer.
fn chamfer(body: &str, b: [f64; 3]) -> Result<(), PluginError> {
    let e = |dx: f64, dy: f64, dz: f64| json!([b[0] + dx, b[1] + dy, b[2] + dz]);
    run(
        "solid.chamfer",
        json!({
            "body": body,
            "distance": CHAMFER_DISTANCE,
            "tangent_chain": false,
            "edges": [
                e(0.0, 4.0, 2.0), e(4.0, 0.0, 2.0), e(0.0, -4.0, 2.0), e(-4.0, 0.0, 2.0),
                e(0.0, -4.0, -2.0), e(4.0, 0.0, -2.0), e(0.0, 4.0, -2.0), e(-4.0, 0.0, -2.0),
                e(-4.0, -4.0, 0.0), e(4.0, -4.0, 0.0), e(4.0, 4.0, 0.0), e(-4.0, 4.0, 0.0)
            ],
        }),
    )?;
    Ok(())
}

/// Reads the active design's body names and returns an unused canonical `hb-...` name, then
/// `<name>a`, `<name>b` … when that name is already taken.
fn unique_body_name(family: &str, dims: &str) -> Result<String, PluginError> {
    let document = reply(
        "document.inspect",
        json!({
            "bodies": "names",
            "measure": false,
            "timeline": false,
            "sketches": false,
        }),
    )?;
    let used: Vec<&str> = document
        .get("bodies")
        .and_then(Value::as_array)
        .map(|names| names.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();

    let base = canonical_body_name(family, dims);
    if !used.contains(&base.as_str()) {
        return Ok(base);
    }
    let mut index = 0u32;
    loop {
        let name = format!("{base}{}", suffix(index));
        if !used.contains(&name.as_str()) {
            return Ok(name);
        }
        index += 1;
    }
}

/// Formats every generated body name using the public `hb-...` naming convention.
fn canonical_body_name(family: &str, dims: &str) -> String {
    match family {
        "C" | "LF" | "L" | "T" | "TC" | "S" | "U" => {
            format!("hb-brick-{}-{dims}", family.to_ascii_lowercase())
        }
        "Brick mount" => format!("hb-mount-board-{dims}"),
        "Brick mount opposite" => format!("hb-mount-board-opposite-{dims}"),
        "Electronics board" => format!("hb-board-electronics-{dims}"),
        "Screw easy" | "Screw slot" => {
            let kind = if family == "Screw easy" {
                "easy"
            } else {
                "slot"
            };
            let mut fields = dims.split_whitespace();
            let length = fields.next().unwrap_or_default();
            let smooth = fields
                .next()
                .map(|value| format!("-s{}", value.trim_start_matches('s')))
                .unwrap_or_default();
            format!("hb-screw-{kind}-l{length}{smooth}")
        }
        "Nut" => {
            let mut fields = dims.split_whitespace();
            let kind = fields.next().unwrap_or_default();
            let mut height = "1";
            let mut strong = false;
            for field in fields {
                if field == "strong" {
                    strong = true;
                } else if let Some(value) = field.strip_prefix('h') {
                    height = value;
                }
            }
            format!(
                "hb-nut-{kind}-h{height}{}",
                if strong { "-strong" } else { "" }
            )
        }
        "Clip A" => format!("hb-clip-a-l{dims}"),
        "Clip" => format!("hb-clip-standard-l{dims}"),
        "Clip M4" => format!("hb-clip-m4-l{dims}"),
        "Locker" => {
            let mut fields = dims.split_whitespace();
            let length = fields.next().unwrap_or_default();
            let strong = fields.any(|field| field == "strong");
            format!("hb-locker-l{length}{}", if strong { "-strong" } else { "" })
        }
        "Gear" => {
            if let Some((first, second)) = dims.split_once('-') {
                format!("hb-gear-pair-{first}t-{second}t")
            } else {
                format!("hb-gear-{dims}t")
            }
        }
        "Spring" => format!("hb-spring-{}", dims.replace('-', "x")),
        "Wheel" => format!("hb-wheel-d{dims}"),
        "Motors SG90" => format!("hb-motor-sg90-{dims}"),
        "Motors SG90 opposite shaft" => format!("hb-motor-sg90-opposite-shaft-{dims}"),
        "Motors SG90 shaft" => format!("hb-motor-sg90-shaft-{}", dims.replace(' ', "-")),
        "Motors SG90 side shaft" => format!("hb-motor-sg90-side-shaft-{}", dims.replace(' ', "-")),
        "Cover" => {
            let (kind, remainder) = dims.split_once('-').unwrap_or((dims, ""));
            let (dimensions, thickness) = remainder.rsplit_once('-').unwrap_or((remainder, ""));
            format!(
                "hb-cover-{}-{}-t{}",
                kind.to_ascii_lowercase(),
                dimensions,
                thickness
            )
        }
        _ => format!(
            "hb-{}-{}",
            family.to_ascii_lowercase().replace(' ', "-"),
            dims.to_ascii_lowercase().replace(' ', "-")
        ),
    }
}

/// Returns an unused timeline feature name, including sketches left behind by repeated previews.
fn unique_feature_name(base: &str) -> Result<String, PluginError> {
    let document = reply(
        "document.inspect",
        json!({
            "bodies": false,
            "measure": false,
            "timeline": "summary",
        }),
    )?;
    let used: Vec<&str> = document
        .get("timeline")
        .and_then(Value::as_array)
        .map(|features| {
            features
                .iter()
                .filter_map(|feature| feature.get("name").and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default();
    if !used.contains(&base) {
        return Ok(base.to_owned());
    }
    let mut index = 0u32;
    loop {
        let name = format!("{base}{}", suffix(index));
        if !used.contains(&name.as_str()) {
            return Ok(name);
        }
        index += 1;
    }
}

/// `a`, `b`, …, `z`, then `27`, `28`, … so the suffix never overflows and stays readable.
fn suffix(index: u32) -> String {
    if index < 26 {
        char::from(b'a' + index as u8).to_string()
    } else {
        (index + 1).to_string()
    }
}

/// A whole number of bricks from 1 to 30, or the default when the field is left out.
fn count(params: &Value, field: &str, default: u32) -> Result<u32, PluginError> {
    count_range(params, field, default, 1, MAX_PER_SIDE)
}

/// A whole number from `min` to `max`, or the default when the field is left out.
fn count_range(
    params: &Value,
    field: &str,
    default: u32,
    min: u32,
    max: u32,
) -> Result<u32, PluginError> {
    match params.get(field) {
        None | Some(Value::Null) => Ok(default),
        Some(value) => {
            let number = value
                .as_f64()
                .ok_or_else(|| invalid(field, count_message(min, max)))?;
            if !number.is_finite()
                || number.fract() != 0.0
                || number < min as f64
                || number > max as f64
            {
                return Err(invalid(field, count_message(min, max)));
            }
            Ok(number as u32)
        }
    }
}

fn count_message(min: u32, max: u32) -> String {
    format!("must be a whole number from {min} to {max}")
}

/// A true/false field, or the default when it is left out or not a boolean.
fn flag(params: &Value, field: &str, default: bool) -> Result<bool, PluginError> {
    match params.get(field) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Bool(value)) => Ok(*value),
        Some(_) => Err(invalid(field, "must be true or false")),
    }
}

/// A length in mm from `min` to `max`, or the default when the field is left out.
fn number(
    params: &Value,
    field: &str,
    default: f64,
    min: f64,
    max: f64,
) -> Result<f64, PluginError> {
    match params.get(field) {
        None | Some(Value::Null) => Ok(default),
        Some(value) => {
            let number = value
                .as_f64()
                .ok_or_else(|| invalid(field, number_message(min, max)))?;
            if !number.is_finite() || number < min || number > max {
                return Err(invalid(field, number_message(min, max)));
            }
            Ok(number)
        }
    }
}

fn number_message(min: f64, max: f64) -> String {
    format!("must be a number from {min} to {max}")
}

/// A length for a body name, without a trailing `.0`.
fn millimetres(value: f64) -> String {
    let rounded = (value * 1000.0).round() / 1000.0;
    if rounded.fract() == 0.0 {
        format!("{}", rounded as i64)
    } else {
        format!("{rounded}")
    }
}

#[cfg(test)]
mod naming_tests {
    use super::canonical_body_name;

    #[test]
    fn generated_names_use_the_hb_hyphenated_convention() {
        let cases = [
            ("C", "2x2x1", "hb-brick-c-2x2x1"),
            ("LF", "4x2", "hb-brick-lf-4x2"),
            ("L", "2x2x1", "hb-brick-l-2x2x1"),
            ("T", "5", "hb-brick-t-5"),
            ("TC", "5x3", "hb-brick-tc-5x3"),
            ("S", "2x2x2x1", "hb-brick-s-2x2x2x1"),
            ("U", "2x3x4x2", "hb-brick-u-2x3x4x2"),
            ("Brick mount", "30x27.5", "hb-mount-board-30x27.5"),
            (
                "Brick mount opposite",
                "30x27.5",
                "hb-mount-board-opposite-30x27.5",
            ),
            (
                "Electronics board",
                "30x27.5",
                "hb-board-electronics-30x27.5",
            ),
            ("Screw easy", "3 s8", "hb-screw-easy-l3-s8"),
            ("Screw slot", "3", "hb-screw-slot-l3"),
            ("Nut", "easy", "hb-nut-easy-h1"),
            ("Nut", "hex strong h3", "hb-nut-hex-h3-strong"),
            ("Clip A", "3", "hb-clip-a-l3"),
            ("Clip", "3", "hb-clip-standard-l3"),
            ("Clip M4", "3", "hb-clip-m4-l3"),
            ("Locker", "3 strong", "hb-locker-l3-strong"),
            ("Gear", "16", "hb-gear-16t"),
            ("Gear", "16-32", "hb-gear-pair-16t-32t"),
            ("Spring", "2-3-2", "hb-spring-2x3x2"),
            ("Wheel", "32", "hb-wheel-d32"),
            ("Motors SG90", "3-4-3", "hb-motor-sg90-3-4-3"),
            ("Motors SG90 shaft", "3-hole", "hb-motor-sg90-shaft-3-hole"),
            ("Cover", "CPC-5x4x3-1", "hb-cover-cpc-5x4x3-t1"),
            ("Cover", "CP-5x4-1", "hb-cover-cp-5x4-t1"),
            ("Cover", "CPV-5x4-1", "hb-cover-cpv-5x4-t1"),
            ("Cover", "CPW-5x4-1", "hb-cover-cpw-5x4-t1"),
        ];

        for (family, dims, expected) in cases {
            assert_eq!(canonical_body_name(family, dims), expected);
        }
    }
}

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.to_string(),
    })
}

export!(Plugin);
