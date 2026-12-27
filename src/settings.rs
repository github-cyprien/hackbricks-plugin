use super::*;

pub(super) fn selector_field(entry: &str) -> Option<&'static str> {
    match entry {
        "part" => Some("family"),
        "attach" => Some("type"),
        "motors" => Some("motor"),
        "cover" => Some("cover_type"),
        _ => None,
    }
}

pub(super) fn settings_key(entry: &str, params: &Value) -> Option<String> {
    let kind = setting_kind(entry, params)?;
    Some(format!("{REMEMBER_KEY_PREFIX}{entry}.{kind}"))
}

pub(super) fn last_settings_key(entry: &str) -> Option<&'static str> {
    match entry {
        "part" => Some("io.hackbricks.settings.part.last"),
        "attach" => Some("io.hackbricks.settings.attach.last"),
        "motors" => Some("io.hackbricks.settings.motors.last"),
        "cover" => Some("io.hackbricks.settings.cover.last"),
        _ => None,
    }
}

pub(super) fn setting_kind(entry: &str, params: &Value) -> Option<String> {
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

pub(super) fn initial_dialog_values(entry: &str, params: &Value) -> bool {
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

pub(super) fn remembered_params(entry: &str, params: &Value) -> Value {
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

pub(super) fn save_remembered(entry: &str, params: &Value) -> Result<(), PluginError> {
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
