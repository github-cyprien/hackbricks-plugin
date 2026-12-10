//! HackBricks: generates HackBricks parts in the open design.
//!
//! Five families, each its own entry: C (a 3D grid), L and LF (L shaped), S and U (three
//! segments). Every cell is the standard HackBrick: an 8 x 8 x 4 mm block with an hourglass hole
//! through it (two cones meeting at a 2.6 mm waist) and 0.4 mm fillets on its twelve outer edges.
//! Every hole points up (Z). Cells are one brick pitch apart (8 mm in X and Y); a part is centred
//! on the origin, its cells joined into one body, placed in its own component.

wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

use craft::plugin::commands;
use craft::plugin::types::{FieldFailure, PluginError};
use exports::craft::plugin::entry::Guest;
use serde_json::{json, Value};

const BRICK_SIZE: f64 = 8.0;
const BRICK_HEIGHT: f64 = 4.0;
const FILLET_RADIUS: f64 = 0.4;
const MAX_BRICKS: u32 = 30;

struct Plugin;

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        if entry != "part" {
            return Err(invalid("entry", format!("no entry `{entry}`")));
        }
        let family = params
            .get("family")
            .and_then(Value::as_str)
            .unwrap_or("C")
            .to_ascii_uppercase();
        let (family, cells, dims) = match family.as_str() {
            "C" => {
                let l = count(&params, "length", 2)?;
                let w = count(&params, "width", 2)?;
                let h = count(&params, "height", 1)?;
                ("C", cube_cells(l, w, h), format!("{l}x{w}x{h}"))
            }
            "L" => {
                let l = count(&params, "length", 2)?;
                let d = count(&params, "depth", 2)?;
                let h = count(&params, "height", 1)?;
                ("L", l_cells(l, d, h), format!("{l}x{d}x{h}"))
            }
            "LF" => {
                let l = count(&params, "length", 4)?;
                let w = count(&params, "width", 2)?;
                ("LF", lf_cells(l, w), format!("{l}x{w}"))
            }
            "S" => {
                let l = count(&params, "length", 2)?;
                let d = count(&params, "depth", 2)?;
                let h = count(&params, "height", 1)?;
                ("S", s_cells(l, d, h), format!("{l}x{d}x{h}"))
            }
            "U" => {
                let l = count(&params, "length", 2)?;
                let d = count(&params, "depth", 2)?;
                let h = count(&params, "height", 1)?;
                ("U", u_cells(l, d, h), format!("{l}x{d}x{h}"))
            }
            _ => return Err(invalid("family", format!("no family `{family}`"))),
        };
        make_part(family, &dims, &cells)
    }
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

/// L: a foot of `length` bricks along Y on the floor, a wall of `height` bricks up in Z at its
/// end, and a branch of `depth` bricks along X leaving the wall at the floor.
fn l_cells(length: u32, depth: u32, height: u32) -> Vec<(i64, i64, i64)> {
    let mut cells = Vec::new();
    // Foot along Y.
    for y in 0..length as i64 {
        cells.push((0, y, 0));
    }
    // Wall up in Z at the end of the foot.
    for z in 1..height as i64 {
        cells.push((0, length as i64 - 1, z));
    }
    // Branch along X at the floor, from the wall.
    for x in 1..depth as i64 {
        cells.push((x, length as i64 - 1, 0));
    }
    cells
}

/// S: a foot of `length` bricks along Y on the floor, a wall of `height` bricks up in Z at its
/// end, and a return of `depth` bricks along X at the top.
fn s_cells(length: u32, depth: u32, height: u32) -> Vec<(i64, i64, i64)> {
    let mut cells = Vec::new();
    // Foot along Y.
    for y in 0..length as i64 {
        cells.push((0, y, 0));
    }
    // Wall up in Z.
    for z in 1..height as i64 {
        cells.push((0, length as i64 - 1, z));
    }
    // Return along X at the top.
    for x in 1..depth as i64 {
        cells.push((x, length as i64 - 1, height as i64 - 1));
    }
    cells
}

/// U: two feet of `length` bricks along Y on the floor, and a wall of `height` bricks up in Z
/// joining them, `depth` bricks wide along X.
fn u_cells(length: u32, depth: u32, height: u32) -> Vec<(i64, i64, i64)> {
    let mut cells = Vec::new();
    // First foot along Y.
    for y in 0..length as i64 {
        cells.push((0, y, 0));
    }
    // Wall up in Z, `depth` bricks wide along X.
    for x in 0..depth as i64 {
        for z in 1..height as i64 {
            cells.push((x, length as i64 - 1, z));
        }
    }
    // Second foot along Y, at the far end of the wall in X.
    for y in 0..length as i64 {
        cells.push((depth as i64 - 1, y, 0));
    }
    cells
}

/// Builds the part, centres it on the origin, and puts it in its own component.
///
/// The part is made one layer per Z, each layer from one brick (hole and fillets included)
/// repeated across X and Y with `solid.pattern.rectangular`. The layers are then joined up in Z.
/// In a live preview (`plugin.preview` answers true) the holes and fillets are left out: the
/// shape is the same, so the preview redraws in a fraction of the time.
fn make_part(family: &str, dims: &str, cells: &[(i64, i64, i64)]) -> Result<String, PluginError> {
    let body = unique_body_name(family, dims)?;

    if cells.is_empty() {
        return Err(invalid("size", "the part has no bricks"));
    }
    let preview = is_preview();

    // Centre the part on the origin: half of its extent in each direction.
    let xs: Vec<i64> = cells.iter().map(|c| c.0).collect();
    let ys: Vec<i64> = cells.iter().map(|c| c.1).collect();
    let zs: Vec<i64> = cells.iter().map(|c| c.2).collect();
    let x0 = *xs.iter().min().unwrap_or(&0);
    let x1 = *xs.iter().max().unwrap_or(&0);
    let y0 = *ys.iter().min().unwrap_or(&0);
    let y1 = *ys.iter().max().unwrap_or(&0);
    let z0 = *zs.iter().min().unwrap_or(&0);
    let z1 = *zs.iter().max().unwrap_or(&0);
    let size = [(x1 - x0 + 1) as u32, (y1 - y0 + 1) as u32, (z1 - z0 + 1) as u32];
    let cx = (x0 + x1) as f64 / 2.0 * BRICK_SIZE;
    let cy = (y0 + y1) as f64 / 2.0 * BRICK_SIZE;
    let cz = (z0 + z1) as f64 / 2.0 * BRICK_HEIGHT;

    // The cells grouped by layer (z), each layer as a list of (x, y).
    let mut layers: Vec<(i64, Vec<(i64, i64)>)> = Vec::new();
    for &(x, y, z) in cells {
        match layers.iter_mut().find(|(lz, _)| *lz == z) {
            Some((_, list)) => list.push((x, y)),
            None => layers.push((z, vec![(x, y)])),
        }
    }
    layers.sort_by_key(|(z, _)| *z);

    let layer_body = |index: usize| -> String {
        if index == 0 {
            body.clone()
        } else {
            format!("{body}__layer{index}")
        }
    };

    for (index, (z, plan)) in layers.iter().enumerate() {
        let layer = layer_body(index);
        // The layer's cells, split into horizontal runs (contiguous cells in a row). Each run is
        // one brick repeated with a pattern; a lone cell is a run of one.
        let runs = row_runs(plan);
        let mut run_bodies: Vec<String> = Vec::new();
        for (run_index, run) in runs.iter().enumerate() {
            let start = run[0];
            let base = [
                start.0 as f64 * BRICK_SIZE - cx,
                start.1 as f64 * BRICK_SIZE - cy,
                *z as f64 * BRICK_HEIGHT - cz,
            ];
            let run_body = format!("{body}__r{index}_{run_index}");
            commands::run(
                "solid.box",
                &json!({
                    "length": BRICK_SIZE,
                    "width": BRICK_SIZE,
                    "height": BRICK_HEIGHT,
                    "center": base,
                    "body_name": &run_body,
                })
                .to_string(),
            )?;
            if !preview {
                hole(&run_body, base)?;
                fillet(&run_body, base)?;
            }
            if run.len() > 1 {
                commands::run(
                    "solid.pattern.rectangular",
                    &json!({
                        "bodies": [&run_body],
                        "dir1": [1.0, 0.0, 0.0],
                        "count1": run.len() as u32,
                        "spacing1": BRICK_SIZE,
                        "join": true,
                    })
                    .to_string(),
                )?;
            }
            run_bodies.push(run_body);
        }

        // Join the runs into the layer, then give the layer the part's name.
        if let Some((first, rest)) = run_bodies.split_first() {
            if !rest.is_empty() {
                commands::run(
                    "solid.combine",
                    &json!({
                        "target": first,
                        "tools": rest,
                        "operation": "join",
                        "keep_tools": false,
                    })
                    .to_string(),
                )?;
            }
            if first != &layer {
                commands::run(
                    "body.rename",
                    &json!({"body": first, "name": &layer}).to_string(),
                )?;
            }
        }
    }

    // Join the layers up in Z into the one body.
    for (index, _) in layers.iter().enumerate().skip(1) {
        let layer = layer_body(index);
        commands::run(
            "solid.combine",
            &json!({"target": &body, "tools": [&layer], "operation": "join", "keep_tools": false})
                .to_string(),
        )?;
    }

    // Each new HackBricks part gets its own component, so parts can be jointed to each other.
    let moved = commands::run("component.from_bodies", &json!({"bodies": [&body]}).to_string())?;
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
        "family": family,
        "size": size,
        "bricks": cells.len(),
        "preview": preview,
        "body": &body,
        "component": &body,
    })
    .to_string())
}

/// The cells of a layer split into horizontal runs: contiguous cells on the same row, left to
/// right. Each run is one row segment, so a straight row becomes one pattern.
fn row_runs(plan: &[(i64, i64)]) -> Vec<Vec<(i64, i64)>> {
    let mut rows: Vec<(i64, Vec<i64>)> = Vec::new();
    for &(x, y) in plan {
        match rows.iter_mut().find(|(row, _)| *row == y) {
            Some((_, xs)) => xs.push(x),
            None => rows.push((y, vec![x])),
        }
    }
    rows.sort_by_key(|(y, _)| *y);
    let mut runs = Vec::new();
    for (y, mut xs) in rows {
        xs.sort_unstable();
        let mut run: Vec<i64> = Vec::new();
        for x in xs {
            if run.last().is_some_and(|last| *last + 1 != x) {
                runs.push(run.iter().map(|cx| (*cx, y)).collect());
                run.clear();
            }
            run.push(x);
        }
        if !run.is_empty() {
            runs.push(run.iter().map(|cx| (*cx, y)).collect());
        }
    }
    runs
}

/// Whether this run is a live preview of a dialog.
fn is_preview() -> bool {
    match commands::run("plugin.preview", "{}") {
        Ok(reply) => serde_json::from_str::<Value>(&reply)
            .ok()
            .and_then(|v| v.get("preview").and_then(Value::as_bool))
            .unwrap_or(false),
        Err(_) => false,
    }
}

/// The hourglass hole through the brick centred at `b`.
fn hole(body: &str, b: [f64; 3]) -> Result<(), PluginError> {
    commands::run(
        "solid.cone",
        &json!({
            "radius": 3.4,
            "top_radius": 2.6,
            "height": BRICK_HEIGHT / 2.0,
            "base": [b[0], b[1], b[2] - BRICK_HEIGHT / 2.0],
            "axis": "Z",
            "operation": "cut",
            "targets": [body],
        })
        .to_string(),
    )?;
    commands::run(
        "solid.cone",
        &json!({
            "radius": 2.6,
            "top_radius": 3.4,
            "height": BRICK_HEIGHT / 2.0,
            "base": [b[0], b[1], b[2]],
            "axis": "Z",
            "operation": "cut",
            "targets": [body],
        })
        .to_string(),
    )?;
    Ok(())
}

/// The twelve outer edges of the brick centred at `b`, picked at their midpoints.
fn fillet(body: &str, b: [f64; 3]) -> Result<(), PluginError> {
    let e = |dx: f64, dy: f64, dz: f64| json!([b[0] + dx, b[1] + dy, b[2] + dz]);
    commands::run(
        "solid.fillet",
        &json!({
            "body": body,
            "radius": FILLET_RADIUS,
            "tangent_chain": false,
            "edges": [
                e(0.0, 4.0, 2.0), e(4.0, 0.0, 2.0), e(0.0, -4.0, 2.0), e(-4.0, 0.0, 2.0),
                e(0.0, -4.0, -2.0), e(4.0, 0.0, -2.0), e(0.0, 4.0, -2.0), e(-4.0, 0.0, -2.0),
                e(-4.0, -4.0, 0.0), e(4.0, -4.0, 0.0), e(4.0, 4.0, 0.0), e(-4.0, 4.0, 0.0)
            ],
        })
        .to_string(),
    )?;
    Ok(())
}

/// Reads the active design's body names and returns an unused `HackBrick <family> <dims>` name,
/// then `<name>b`, `<name>c` … when that name is already taken.
fn unique_body_name(family: &str, dims: &str) -> Result<String, PluginError> {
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

    let base = format!("HackBrick {family} {dims}");
    if !used.contains(&base.as_str()) {
        return Ok(base);
    }
    let mut index = 2u32;
    loop {
        let suffix = ((b'a' + (index - 2) as u8) as char).to_string();
        let name = format!("{base}{suffix}");
        if !used.contains(&name.as_str()) {
            return Ok(name);
        }
        index += 1;
    }
}

/// A whole number of bricks from 1 to 30, or the default when the field is left out.
fn count(params: &Value, field: &str, default: u32) -> Result<u32, PluginError> {
    match params.get(field) {
        None | Some(Value::Null) => Ok(default),
        Some(value) => {
            let number = value.as_f64().ok_or_else(|| invalid(field, count_message()))?;
            if !number.is_finite()
                || number.fract() != 0.0
                || number < 1.0
                || number > MAX_BRICKS as f64
            {
                return Err(invalid(field, count_message()));
            }
            Ok(number as u32)
        }
    }
}

fn count_message() -> &'static str {
    "must be a whole number from 1 to 30"
}

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.to_string(),
    })
}

export!(Plugin);
