//! HackBricks: generates HackBricks parts in the open design.
//!
//! Five families, each its own entry: C (a 3D grid), L and LF (L shaped), S and U (three
//! segments). Every cell is the standard HackBrick: an 8 x 8 x 4 mm block with an hourglass hole
//! through it (two cones meeting at a 2.6 mm waist) and 0.2 mm chamfers on its twelve outer edges.
//! Holes point up (Z), except the L wall, whose bricks are turned 90° so its holes point along Y.
//! Cells are one brick pitch apart (8 mm in X and Y); a part is centred on the origin, its cells
//! joined into one body, placed in its own component.

wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

use craft::plugin::commands;
use craft::plugin::types::{FieldFailure, PluginError};
use exports::craft::plugin::entry::Guest;
use serde_json::{json, Value};

const BRICK_SIZE: f64 = 8.0;
const BRICK_HEIGHT: f64 = 4.0;
const CHAMFER_DISTANCE: f64 = 0.2;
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
                let w = count(&params, "width", 2)?;
                let h = count(&params, "height", 1)?;
                return make_l(l, w, h);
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
/// Each layer is split into rectangles of cells; each rectangle is one brick (hole and chamfers
/// included) repeated across X and Y with a single `solid.pattern.rectangular`. Identical layers
/// are repeated up Z with a second pattern, and the rectangles and layers are joined into one
/// body. In a live preview (`plugin.preview` answers true) the holes and chamfers are left out:
/// the shape is the same, so the preview redraws in a fraction of the time.
fn make_part(family: &str, dims: &str, cells: &[(i64, i64, i64)]) -> Result<String, PluginError> {
    let mut cells: Vec<(i64, i64, i64)> = cells.to_vec();
    cells.sort_unstable();
    cells.dedup();
    if cells.is_empty() {
        return Err(invalid("size", "the part has no bricks"));
    }
    let body = unique_body_name(family, dims)?;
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
    for &(x, y, z) in &cells {
        match layers.iter_mut().find(|(lz, _)| *lz == z) {
            Some((_, list)) => list.push((x, y)),
            None => layers.push((z, vec![(x, y)])),
        }
    }
    layers.sort_by_key(|(z, _)| *z);

    // Consecutive layers with the same cells become one layer body repeated up Z.
    let mut groups: Vec<(i64, u32, Vec<(i64, i64)>)> = Vec::new();
    for (z, mut plan) in layers {
        plan.sort_unstable();
        plan.dedup();
        match groups.last_mut() {
            Some((_, count, last)) if *last == plan => *count += 1,
            _ => groups.push((z, 1, plan)),
        }
    }

    let mut built: Vec<String> = Vec::new();
    for (index, (z, count, plan)) in groups.iter().enumerate() {
        let layer = if index == 0 {
            body.clone()
        } else {
            format!("{body}__layer{index}")
        };
        build_layer(&layer, plan, *z, cx, cy, cz, preview)?;
        if *count > 1 {
            commands::run(
                "solid.pattern.rectangular",
                &json!({
                    "bodies": [&layer],
                    "dir1": [0.0, 0.0, 1.0],
                    "count1": count,
                    "spacing1": BRICK_HEIGHT,
                    "join": true,
                })
                .to_string(),
            )?;
        }
        built.push(layer);
    }

    // Join the layers up in Z into the one body.
    for layer in built.iter().skip(1) {
        commands::run(
            "solid.combine",
            &json!({"target": &body, "tools": [layer], "operation": "join", "keep_tools": false})
                .to_string(),
        )?;
    }

    into_component(&body)?;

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

/// Builds the L: a foot on the floor and a wall of turned bricks at its end.
///
/// The foot bricks have their holes up (Z). The wall bricks are the same brick turned 90° about
/// X, so their holes point along Y; one turned brick is repeated in X and Z with a single
/// rectangular pattern, and the copies keep the turn. A rounded corner block fills the step under
/// the wall. The foot, wall and corner blocks are joined into one body on the origin.
fn make_l(length: u32, width: u32, height: u32) -> Result<String, PluginError> {
    let dims = format!("{length}x{width}x{height}");
    let body = unique_body_name("L", &dims)?;
    let preview = is_preview();

    // Centre of the finished part, from its extents before centring: X = width * 8 mm,
    // Y = length * 8 + 4 mm (the wall's thickness), Z = height * 8 + 4 mm (the foot plus wall).
    let cx = 4.0 * width as f64 - 4.0;
    let cy = 4.0 * length as f64 - 2.0;
    let cz = 4.0 * height as f64;

    // Foot: one brick at the first cell, repeated along Y and then across X.
    let foot = [-cx, -cy, -cz];
    brick_up(&body, foot, preview)?;
    let mut pattern = json!({"bodies": [&body], "join": true});
    let mut patterned = false;
    if length > 1 {
        pattern["dir1"] = json!([0.0, 1.0, 0.0]);
        pattern["count1"] = json!(length);
        pattern["spacing1"] = json!(BRICK_SIZE);
        patterned = true;
    }
    if width > 1 {
        if patterned {
            pattern["dir2"] = json!([1.0, 0.0, 0.0]);
            pattern["count2"] = json!(width);
            pattern["spacing2"] = json!(BRICK_SIZE);
        } else {
            pattern["dir1"] = json!([1.0, 0.0, 0.0]);
            pattern["count1"] = json!(width);
            pattern["spacing1"] = json!(BRICK_SIZE);
            patterned = true;
        }
    }
    if patterned {
        commands::run("solid.pattern.rectangular", &pattern.to_string())?;
    }

    // Wall: one brick turned 90° about X, repeated up Z and then across X. Its first course
    // stands on the foot's top (Z = 2 mm before centring) and is one brick tall (8 mm).
    let wall = format!("{body}__wall");
    let wall_base = [
        -cx,
        8.0 * length as f64 - 2.0 - cy,
        6.0 - cz,
    ];
    wall_brick(&wall, wall_base, preview)?;
    let mut wall_pattern = json!({"bodies": [&wall], "join": true});
    let mut wall_patterned = false;
    if height > 1 {
        wall_pattern["dir1"] = json!([0.0, 0.0, 1.0]);
        wall_pattern["count1"] = json!(height);
        wall_pattern["spacing1"] = json!(BRICK_SIZE);
        wall_patterned = true;
    }
    if width > 1 {
        if wall_patterned {
            wall_pattern["dir2"] = json!([1.0, 0.0, 0.0]);
            wall_pattern["count2"] = json!(width);
            wall_pattern["spacing2"] = json!(BRICK_SIZE);
        } else {
            wall_pattern["dir1"] = json!([1.0, 0.0, 0.0]);
            wall_pattern["count1"] = json!(width);
            wall_pattern["spacing1"] = json!(BRICK_SIZE);
            wall_patterned = true;
        }
    }
    if wall_patterned {
        commands::run("solid.pattern.rectangular", &wall_pattern.to_string())?;
    }

    // Chamfered corner block filling the step under the wall, one per X column. It is flush with
    // the foot's end face and the wall's bottom face, so its visible faces match the bricks.
    let corner = format!("{body}__corner");
    let corner_base = [-cx, 8.0 * length as f64 - 2.0 - cy, -cz];
    corner_block(&corner, corner_base, preview)?;
    if width > 1 {
        commands::run(
            "solid.pattern.rectangular",
            &json!({
                "bodies": [&corner],
                "dir1": [1.0, 0.0, 0.0],
                "count1": width,
                "spacing1": BRICK_SIZE,
                "join": true,
            })
            .to_string(),
        )?;
    }

    commands::run(
        "solid.combine",
        &json!({
            "target": &body,
            "tools": [&wall, &corner],
            "operation": "join",
            "keep_tools": false,
        })
        .to_string(),
    )?;

    into_component(&body)?;

    Ok(json!({
        "family": "L",
        "size": [width, length, height],
        "bricks": width * (length + height),
        "preview": preview,
        "body": &body,
        "component": &body,
    })
    .to_string())
}

/// Builds one layer as a set of rectangles. Each rectangle is one brick (hole and chamfers
/// included) repeated across X and Y with a single `solid.pattern.rectangular`; the rectangles
/// are then joined into `name`.
fn build_layer(
    name: &str,
    plan: &[(i64, i64)],
    z: i64,
    cx: f64,
    cy: f64,
    cz: f64,
    preview: bool,
) -> Result<(), PluginError> {
    let mut parts: Vec<String> = Vec::new();
    for (index, &(x, y, width, height)) in rectangles(plan).iter().enumerate() {
        let part = if index == 0 {
            name.to_string()
        } else {
            format!("{name}__rect{index}")
        };
        let base = [
            x as f64 * BRICK_SIZE - cx,
            y as f64 * BRICK_SIZE - cy,
            z as f64 * BRICK_HEIGHT - cz,
        ];
        brick_up(&part, base, preview)?;

        // One pattern fills the rectangle: rows along Y, columns along X.
        let mut pattern = json!({"bodies": [&part], "join": true});
        let mut patterned = false;
        if height > 1 {
            pattern["dir1"] = json!([0.0, 1.0, 0.0]);
            pattern["count1"] = json!(height);
            pattern["spacing1"] = json!(BRICK_SIZE);
            patterned = true;
        }
        if width > 1 {
            if patterned {
                pattern["dir2"] = json!([1.0, 0.0, 0.0]);
                pattern["count2"] = json!(width);
                pattern["spacing2"] = json!(BRICK_SIZE);
            } else {
                pattern["dir1"] = json!([1.0, 0.0, 0.0]);
                pattern["count1"] = json!(width);
                pattern["spacing1"] = json!(BRICK_SIZE);
                patterned = true;
            }
        }
        if patterned {
            commands::run("solid.pattern.rectangular", &pattern.to_string())?;
        }
        parts.push(part);
    }

    if let Some((first, rest)) = parts.split_first() {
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
    let mut previous: Vec<(i64, i64, usize)> = Vec::new();
    for (y, mut xs) in rows {
        xs.sort_unstable();
        xs.dedup();

        let mut runs: Vec<(i64, i64)> = Vec::new();
        if let Some((&first, rest)) = xs.split_first() {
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
        }

        let mut current = Vec::new();
        for (start, len) in runs {
            if let Some(&(_, _, index)) =
                previous.iter().find(|(px, pl, _)| *px == start && *pl == len)
            {
                rectangles[index].3 += 1;
                current.push((start, len, index));
            } else {
                rectangles.push((start, y, len, 1));
                current.push((start, len, rectangles.len() - 1));
            }
        }
        previous = current;
    }
    rectangles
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

/// Creates the standard brick centred at `b`: box, hourglass hole, and 45° chamfers on its twelve
/// outer edges. In a preview the hole and chamfers are left out.
fn brick_up(body: &str, b: [f64; 3], preview: bool) -> Result<(), PluginError> {
    commands::run(
        "solid.box",
        &json!({
            "length": BRICK_SIZE,
            "width": BRICK_SIZE,
            "height": BRICK_HEIGHT,
            "center": b,
            "body_name": body,
        })
        .to_string(),
    )?;
    if !preview {
        hole(body, b)?;
        chamfer(body, b)?;
    }
    Ok(())
}

/// The standard brick turned 90° about X, so its hole points along Y (the L wall).
fn wall_brick(body: &str, b: [f64; 3], preview: bool) -> Result<(), PluginError> {
    brick_up(body, b, preview)?;
    commands::run(
        "solid.move",
        &json!({
            "bodies": [body],
            "axis": [1.0, 0.0, 0.0],
            "angle": "90 deg",
            "origin": b,
        })
        .to_string(),
    )?;
    Ok(())
}

/// The half-depth brick under an L wall: 8 x 4 x 4 mm, with the same 0.2 mm chamfers on its twelve
/// edges as the bricks. It butts against the foot's end face and the wall's bottom face.
fn corner_block(body: &str, b: [f64; 3], preview: bool) -> Result<(), PluginError> {
    const THICKNESS: f64 = BRICK_HEIGHT;
    commands::run(
        "solid.box",
        &json!({
            "length": BRICK_SIZE,
            "width": THICKNESS,
            "height": THICKNESS,
            "center": b,
            "body_name": body,
        })
        .to_string(),
    )?;
    if !preview {
        let hx = BRICK_SIZE / 2.0;
        let hy = THICKNESS / 2.0;
        let hz = THICKNESS / 2.0;
        let e = |dx: f64, dy: f64, dz: f64| json!([b[0] + dx, b[1] + dy, b[2] + dz]);
        commands::run(
            "solid.chamfer",
            &json!({
                "body": body,
                "distance": CHAMFER_DISTANCE,
                "tangent_chain": false,
                "edges": [
                    e(0.0, hy, hz), e(0.0, -hy, hz), e(0.0, hy, -hz), e(0.0, -hy, -hz),
                    e(hx, 0.0, hz), e(-hx, 0.0, hz), e(hx, 0.0, -hz), e(-hx, 0.0, -hz),
                    e(hx, hy, 0.0), e(-hx, hy, 0.0), e(hx, -hy, 0.0), e(-hx, -hy, 0.0)
                ],
            })
            .to_string(),
        )?;
    }
    Ok(())
}

/// Puts the finished body in its own component, so parts can be jointed to one another.
fn into_component(body: &str) -> Result<(), PluginError> {
    let moved = commands::run("component.from_bodies", &json!({"bodies": [body]}).to_string())?;
    let moved: Value =
        serde_json::from_str(&moved).map_err(|e| invalid("component.from_bodies", e))?;
    let made_component = moved
        .get("components")
        .and_then(Value::as_array)
        .is_some_and(|components| !components.is_empty());
    if !made_component {
        return Err(invalid("component", "the new body was not made into a component"));
    }
    Ok(())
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

/// The twelve outer edges of the brick centred at `b`, picked at their midpoints and cut with
/// a 45° chamfer.
fn chamfer(body: &str, b: [f64; 3]) -> Result<(), PluginError> {
    let e = |dx: f64, dy: f64, dz: f64| json!([b[0] + dx, b[1] + dy, b[2] + dz]);
    commands::run(
        "solid.chamfer",
        &json!({
            "body": body,
            "distance": CHAMFER_DISTANCE,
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
