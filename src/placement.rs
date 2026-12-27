use super::*;

#[derive(Clone, Copy)]
pub(super) struct Settle {
    pub(super) place: bool,
    pub(super) align_y: bool,
    pub(super) ground_z: bool,
}

/// Settles the body, puts it in a component, and returns its horizontal offset.
pub(super) fn into_component(body: &str, opts: Settle) -> Result<[f64; 2], PluginError> {
    let offset = if opts.place || opts.align_y || opts.ground_z {
        settle(body, opts)?
    } else {
        [0.0, 0.0]
    };
    component_from_bodies(&[body])?;
    Ok(offset)
}

/// Aligns and optionally moves one body clear of existing bodies.
pub(super) fn settle(body: &str, opts: Settle) -> Result<[f64; 2], PluginError> {
    settle_bodies(&[body.to_string()], opts)
}

/// Aligns and optionally moves a set of bodies clear of other bodies.
pub(super) fn settle_bodies(
    bodies_to_place: &[String],
    opts: Settle,
) -> Result<[f64; 2], PluginError> {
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
                    "no free spot within {} mm along +X; turn off Place beside",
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

/// Reads a body box as `[min_x, max_x, min_y, max_y, min_z, max_z]`.
pub(super) fn bounding_box(entry: &Value) -> Option<[f64; 6]> {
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

/// Returns whether boxes overlap; boxes that only touch are clear.
pub(super) fn boxes_overlap(a: &[f64; 6], b: &[f64; 6]) -> bool {
    a[0] < b[1] && a[1] > b[0] && a[2] < b[3] && a[3] > b[2] && a[4] < b[5] && a[5] > b[4]
}
