//! HackBricks: generates a grid of hollow, filleted bricks in the open design.
//!
//! The brick is the one from the original HackBricks model: an 8 x 8 x 4 mm block with an
//! hourglass hole through it (two cones meeting at a 2.6 mm waist), 0.4 mm fillets on its
//! twelve outer edges, repeated with a rectangular pattern. The plugin form sets how many
//! bricks there are across X (width) and along Y (length).

wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

use craft::plugin::commands;
use craft::plugin::types::{FieldFailure, PluginError};
use exports::craft::plugin::entry::Guest;
use serde_json::{json, Value};

const BRICK_SIZE: f64 = 8.0;
const BRICK_HEIGHT: f64 = 4.0;
const FILLET_RADIUS: f64 = 0.4;
const MAX_BRICKS_PER_SIDE: u32 = 50;

struct Plugin;

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        match entry.as_str() {
            "brick" => {
                let width = count(&params, "width", 1)?;
                let length = count(&params, "length", 3)?;
                make_grid(width, length)
            }
            _ => Err(invalid("entry", format!("no entry `{entry}`"))),
        }
    }
}

/// Builds one brick, then patterns it into a width x length grid.
fn make_grid(width: u32, length: u32) -> Result<String, PluginError> {
    // Do not overwrite a body the design already has: HackBrick, HackBrick 2, ...
    let body = unique_body_name()?;

    // The solid brick, centred on the origin: X and Y from -4 to 4 mm, Z from -2 to 2 mm.
    commands::run(
        "solid.box",
        &json!({
            "length": BRICK_SIZE,
            "width": BRICK_SIZE,
            "height": BRICK_HEIGHT,
            "center": [0.0, 0.0, 0.0],
            "body_name": &body,
        })
        .to_string(),
    )?;

    // Lower half of the hourglass hole: 3.4 mm wide at the bottom, 2.6 mm at the waist.
    commands::run(
        "solid.cone",
        &json!({
            "radius": 3.4,
            "top_radius": 2.6,
            "height": BRICK_HEIGHT / 2.0,
            "base": [0.0, 0.0, -BRICK_HEIGHT / 2.0],
            "axis": "Z",
            "operation": "cut",
            "targets": [&body],
        })
        .to_string(),
    )?;

    // Upper half: 2.6 mm at the waist, 3.4 mm at the top.
    commands::run(
        "solid.cone",
        &json!({
            "radius": 2.6,
            "top_radius": 3.4,
            "height": BRICK_HEIGHT / 2.0,
            "base": [0.0, 0.0, 0.0],
            "axis": "Z",
            "operation": "cut",
            "targets": [&body],
        })
        .to_string(),
    )?;

    // The twelve outer edges, picked at their midpoints (they are on the cube, after the cuts).
    commands::run(
        "solid.fillet",
        &json!({
            "body": &body,
            "radius": FILLET_RADIUS,
            "tangent_chain": false,
            "edges": [
                [0.0, 4.0, 2.0], [4.0, 0.0, 2.0], [0.0, -4.0, 2.0], [-4.0, 0.0, 2.0],
                [0.0, -4.0, -2.0], [4.0, 0.0, -2.0], [0.0, 4.0, -2.0], [-4.0, 0.0, -2.0],
                [-4.0, -4.0, 0.0], [4.0, -4.0, 0.0], [4.0, 4.0, 0.0], [-4.0, 4.0, 0.0]
            ],
        })
        .to_string(),
    )?;

    // Repeat the brick across X (width) and along Y (length); touching copies are joined.
    commands::run(
        "solid.pattern.rectangular",
        &json!({
            "bodies": [&body],
            "dir1": [1.0, 0.0, 0.0],
            "count1": width,
            "spacing1": BRICK_SIZE,
            "dir2": [0.0, 1.0, 0.0],
            "count2": length,
            "spacing2": BRICK_SIZE,
            "join": true,
        })
        .to_string(),
    )?;

    // Each new HackBricks part gets its own component, so parts can be jointed to each other.
    let moved = commands::run(
        "component.from_bodies",
        &json!({"bodies": [&body]}).to_string(),
    )?;
    let moved: Value =
        serde_json::from_str(&moved).map_err(|e| invalid("component.from_bodies", e))?;
    let made_component = moved
        .get("components")
        .and_then(Value::as_array)
        .is_some_and(|components| !components.is_empty());
    if !made_component {
        return Err(invalid("component", "the new body was not made into a component"));
    }

    Ok(json!({
        "brick": [width, length],
        "bricks": width * length,
        "body": &body,
        "component": &body,
    })
    .to_string())
}

/// Reads the active design's body names and returns an unused `HackBrick` name.
fn unique_body_name() -> Result<String, PluginError> {
    let reply = commands::run(
        "document.inspect",
        &json!({
            "bodies": "names",
            "measure": false,
            "timeline": false,
            "sketches": false,
        })
        .to_string(),
    )?;
    let document: Value =
        serde_json::from_str(&reply).map_err(|e| invalid("document.inspect", e))?;
    let used: Vec<&str> = document
        .get("bodies")
        .and_then(Value::as_array)
        .map(|names| names.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();

    let base = "HackBrick";
    if !used.contains(&base) {
        return Ok(base.to_string());
    }
    let mut index = 2;
    loop {
        let name = format!("{base} {index}");
        if !used.contains(&name.as_str()) {
            return Ok(name);
        }
        index += 1;
    }
}

/// A whole number of bricks from 1 to 50, or the default when the field is left out.
fn count(params: &Value, field: &str, default: u32) -> Result<u32, PluginError> {
    match params.get(field) {
        None | Some(Value::Null) => Ok(default),
        Some(value) => {
            let number = value.as_f64().ok_or_else(|| invalid(field, count_message()))?;
            if !number.is_finite()
                || number.fract() != 0.0
                || number < 1.0
                || number > MAX_BRICKS_PER_SIDE as f64
            {
                return Err(invalid(field, count_message()));
            }
            Ok(number as u32)
        }
    }
}

fn count_message() -> &'static str {
    "must be a whole number from 1 to 50"
}

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.to_string(),
    })
}

export!(Plugin);
