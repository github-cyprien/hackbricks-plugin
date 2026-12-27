use super::*;

#[derive(Clone, Copy)]
pub(super) enum BrickFamily {
    C,
    Lf,
    L,
    T,
    Tc,
    S,
    U,
}

impl BrickFamily {
    pub(super) fn from_key(key: &str) -> Self {
        match key {
            "C" => Self::C,
            "LF" => Self::Lf,
            "L" => Self::L,
            "T" => Self::T,
            "TC" => Self::Tc,
            "S" => Self::S,
            "U" => Self::U,
            _ => unreachable!("brick family was validated by make_part"),
        }
    }

    pub(super) fn key(self) -> &'static str {
        match self {
            Self::C => "C",
            Self::Lf => "LF",
            Self::L => "L",
            Self::T => "T",
            Self::Tc => "TC",
            Self::S => "S",
            Self::U => "U",
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum ScrewStyle {
    Easy,
    Slot,
}

#[derive(Clone, Copy)]
pub(super) enum NutStyle {
    Easy,
    Hex,
}

#[derive(Clone, Copy)]
pub(super) enum ClipStyle {
    A,
    Standard,
    M4,
}

#[derive(Clone, Copy)]
pub(super) enum MotorStyle {
    Opposite,
    SideShaft,
    ServoShaft,
}

#[derive(Clone, Copy)]
pub(super) enum CoverStyle {
    Box,
    Plate,
    Vertical,
    Wall,
}

pub(super) enum BodyName {
    Brick {
        family: BrickFamily,
        dimensions: Vec<u32>,
    },
    BoardMount {
        board_length_mm: f64,
        board_width_mm: f64,
        opposite: bool,
    },
    ElectronicsBoard {
        board_length_mm: f64,
        board_width_mm: f64,
    },
    Screw {
        style: ScrewStyle,
        length: u32,
        smooth_mm: Option<f64>,
    },
    Nut {
        style: NutStyle,
        height: u32,
        strong: bool,
    },
    Clip {
        style: ClipStyle,
        length: u32,
    },
    Locker {
        length: u32,
        strong: bool,
    },
    Gear {
        first: u32,
        second: Option<u32>,
    },
    Spring {
        before: u32,
        length: u32,
        after: u32,
    },
    Wheel {
        diameter: u32,
    },
    Motor(MotorStyle),
    Cover {
        style: CoverStyle,
        dimensions: Vec<u32>,
        thickness_mm: f64,
    },
}

/// Returns an unused canonical body name, adding a suffix when needed.
pub(super) fn unique_body_name(name: BodyName) -> Result<String, PluginError> {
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

    let base = canonical_body_name(&name);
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

/// Formats a typed body name using the public `hb-...` naming convention.
pub(super) fn canonical_body_name(name: &BodyName) -> String {
    match name {
        BodyName::Brick { family, dimensions } => {
            let dimensions = dimensions
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join("x");
            format!(
                "hb-brick-{}-{dimensions}",
                family.key().to_ascii_lowercase()
            )
        }
        BodyName::BoardMount {
            board_length_mm,
            board_width_mm,
            opposite,
        } => format!(
            "hb-mount-board-{}{}x{}",
            if *opposite { "opposite-" } else { "" },
            millimetres(*board_length_mm),
            millimetres(*board_width_mm),
        ),
        BodyName::ElectronicsBoard {
            board_length_mm,
            board_width_mm,
        } => format!(
            "hb-board-electronics-{}x{}",
            millimetres(*board_length_mm),
            millimetres(*board_width_mm),
        ),
        BodyName::Screw {
            style,
            length,
            smooth_mm,
        } => {
            let style = match style {
                ScrewStyle::Easy => "easy",
                ScrewStyle::Slot => "slot",
            };
            let smooth = smooth_mm
                .as_ref()
                .map(|length| format!("-s{}", millimetres(*length)))
                .unwrap_or_default();
            format!("hb-screw-{style}-l{length}{smooth}")
        }
        BodyName::Nut {
            style,
            height,
            strong,
        } => {
            let style = match style {
                NutStyle::Easy => "easy",
                NutStyle::Hex => "hex",
            };
            format!(
                "hb-nut-{style}-h{height}{}",
                if *strong { "-strong" } else { "" }
            )
        }
        BodyName::Clip { style, length } => {
            let style = match style {
                ClipStyle::A => "a",
                ClipStyle::Standard => "standard",
                ClipStyle::M4 => "m4",
            };
            format!("hb-clip-{style}-l{length}")
        }
        BodyName::Locker { length, strong } => {
            format!(
                "hb-locker-l{length}{}",
                if *strong { "-strong" } else { "" }
            )
        }
        BodyName::Gear { first, second } => match second {
            Some(second) => format!("hb-gear-pair-{first}t-{second}t"),
            None => format!("hb-gear-{first}t"),
        },
        BodyName::Spring {
            before,
            length,
            after,
        } => format!("hb-spring-{before}x{length}x{after}"),
        BodyName::Wheel { diameter } => format!("hb-wheel-d{diameter}"),
        BodyName::Motor(style) => match style {
            MotorStyle::Opposite => "hb-motor-sg90-opposite-shaft-3-5-3".to_string(),
            MotorStyle::SideShaft => "hb-motor-sg90-side-shaft-2-5-2".to_string(),
            MotorStyle::ServoShaft => "hb-motor-sg90-shaft-3-hole".to_string(),
        },
        BodyName::Cover {
            style,
            dimensions,
            thickness_mm,
        } => {
            let style = match style {
                CoverStyle::Box => "cpc",
                CoverStyle::Plate => "cp",
                CoverStyle::Vertical => "cpv",
                CoverStyle::Wall => "cpw",
            };
            let dimensions = dimensions
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join("x");
            format!(
                "hb-cover-{style}-{dimensions}-t{}",
                millimetres(*thickness_mm)
            )
        }
    }
}

/// Returns an unused timeline feature name, including repeated preview sketches.
pub(super) fn unique_feature_name(base: &str) -> Result<String, PluginError> {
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

/// Returns `a` through `z`, then numeric suffixes without overflow.
pub(super) fn suffix(index: u32) -> String {
    if index < 26 {
        char::from(b'a' + index as u8).to_string()
    } else {
        (index + 1).to_string()
    }
}
