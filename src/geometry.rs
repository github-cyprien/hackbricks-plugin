use super::{BRICK_HEIGHT, BRICK_SIZE};

pub(super) type LayerPlan = Vec<(i64, i64)>;
pub(super) type LayerGroup = (i64, u32, LayerPlan);

pub(super) fn wheel_outline(rim_radius: f64, tip_radius: f64, preview: bool) -> Vec<[f64; 2]> {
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

/// Samples a module-1 involute outline into one closed sketch polyline. Short root and tip arcs
/// soften transitions while the flank samples follow the involute from the base circle.
pub(super) fn involute_gear_outline(teeth: u32, preview: bool) -> Vec<[f64; 2]> {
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

pub(super) fn involute_half_width(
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

pub(super) fn polar_point(radius: f64, angle: f64) -> [f64; 2] {
    [radius * angle.cos(), radius * angle.sin()]
}

/// C: a full grid, length along Y, width along X, height along Z.
pub(super) fn cube_cells(length: u32, width: u32, height: u32) -> Vec<(i64, i64, i64)> {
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

/// LF: a flat L in XY, with its foot along Y and branch along X.
pub(super) fn lf_cells(length: u32, width: u32) -> Vec<(i64, i64, i64)> {
    let mut cells = Vec::new();
    for y in 0..length as i64 {
        cells.push((0, y, 0));
    }
    for x in 1..width as i64 {
        cells.push((x, length as i64 - 1, 0));
    }
    cells
}

impl Bounds {
    pub(super) fn of(cells: &[(i64, i64, i64)]) -> Self {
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
    pub(super) fn centre(&self) -> [f64; 3] {
        [
            (self.min[0] + self.max[0]) as f64 / 2.0 * BRICK_SIZE,
            (self.min[1] + self.max[1]) as f64 / 2.0 * BRICK_SIZE,
            (self.min[2] + self.max[2]) as f64 / 2.0 * BRICK_HEIGHT,
        ]
    }
}

/// The smallest and largest cell index on each axis.
pub(super) struct Bounds {
    pub(super) min: [i64; 3],
    pub(super) max: [i64; 3],
}

/// Groups identical consecutive XY plans by their Z layer.
pub(super) fn group_layers(cells: &[(i64, i64, i64)]) -> Vec<LayerGroup> {
    use std::collections::BTreeMap;

    let mut by_z: BTreeMap<i64, Vec<(i64, i64)>> = BTreeMap::new();
    for &(x, y, z) in cells {
        by_z.entry(z).or_default().push((x, y));
    }

    let mut groups: Vec<LayerGroup> = Vec::new();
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

/// Splits contiguous layer cells into rectangles, extending equal runs across rows.
pub(super) fn rectangles(plan: &[(i64, i64)]) -> Vec<(i64, i64, i64, i64)> {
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

/// Groups consecutive values into maximal `(start, length)` runs.
pub(super) fn runs(xs: &[i64]) -> Vec<(i64, i64)> {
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

#[cfg(test)]
mod tests {
    use super::{cube_cells, group_layers, involute_gear_outline, rectangles, runs, wheel_outline};

    #[test]
    fn consecutive_values_are_grouped_into_maximal_runs() {
        assert_eq!(runs(&[0, 1, 2, 5, 7, 8]), vec![(0, 3), (5, 1), (7, 2)]);
        assert!(runs(&[]).is_empty());
    }

    #[test]
    fn equal_row_rectangles_extend_and_duplicates_are_ignored() {
        assert_eq!(
            rectangles(&[(0, 0), (1, 0), (0, 1), (1, 1), (4, 0), (4, 0)]),
            vec![(0, 0, 2, 2), (4, 0, 1, 1)]
        );
    }

    #[test]
    fn identical_consecutive_layers_are_grouped() {
        let cells = cube_cells(2, 1, 3);
        let groups = group_layers(&cells);
        assert_eq!(groups, vec![(0, 3, vec![(0, 0), (0, 1)])]);
    }

    #[test]
    fn preview_outlines_are_finite_and_less_detailed() {
        let wheel_full = wheel_outline(12.0, 14.0, false);
        let wheel_preview = wheel_outline(12.0, 14.0, true);
        assert!(wheel_preview.len() < wheel_full.len());
        assert!(wheel_full.iter().flatten().all(|value| value.is_finite()));

        let gear_full = involute_gear_outline(16, false);
        let gear_preview = involute_gear_outline(16, true);
        assert!(gear_preview.len() < gear_full.len());
        assert!(gear_full.iter().flatten().all(|value| value.is_finite()));
    }
}
