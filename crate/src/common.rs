use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    Field {
        field: &'static str,
        reason: String,
    },
}

pub fn field(field: &'static str, reason: impl Into<String>) -> PlanError {
    PlanError::Field {
        field,
        reason: reason.into(),
    }
}

pub fn round(v: f64) -> f64 {
    let r = (v * 1e9).round() / 1e9;
    if r == 0.0 { 0.0 } else { r }
}

pub fn number(
    params: &Value,
    key: &'static str,
    default: f64,
    range: (f64, f64),
) -> Result<f64, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let n = v.as_f64().ok_or_else(|| field(key, "must be a number"))?;
            if n.is_finite() && n >= range.0 && n <= range.1 {
                Ok(n)
            } else {
                Err(field(
                    key,
                    format!("must be between {} and {}", range.0, range.1),
                ))
            }
        }
    }
}

pub fn integer(
    params: &Value,
    key: &'static str,
    default: i64,
    range: (i64, i64),
) -> Result<usize, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default as usize),
        Some(v) => {
            let n = v.as_i64().ok_or_else(|| field(key, "must be a whole number"))?;
            if n >= range.0 && n <= range.1 {
                Ok(n as usize)
            } else {
                Err(field(
                    key,
                    format!("must be between {} and {}", range.0, range.1),
                ))
            }
        }
    }
}

pub fn boolean(params: &Value, key: &'static str, default: bool) -> Result<bool, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| field(key, "must be true or false")),
    }
}

pub fn choice(
    params: &Value,
    key: &'static str,
    default: &str,
    allowed: &[&str],
) -> Result<String, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default.to_string()),
        Some(v) => {
            let s = v.as_str().ok_or_else(|| field(key, "must be a string"))?;
            if allowed.contains(&s) {
                Ok(s.to_string())
            } else {
                Err(field(
                    key,
                    format!("must be one of: {}", allowed.join(", ")),
                ))
            }
        }
    }
}

pub fn origin_x(measure: &Value) -> f64 {
    let max_x = measure
        .get("bodies")
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter()
                .filter_map(|b| b.get("bbox")?.get("max")?.get(0)?.as_f64())
                .reduce(f64::max)
        });
    round(max_x.map(|x| x + 10.0).unwrap_or(0.0))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub command: &'static str,
    pub params: Value,
    pub creates: bool,
    pub uses_sketch: bool,
}

pub fn box_step(
    creates: bool,
    body_name: Option<&str>,
    corner: [f64; 3],
    size: [f64; 3],
    op: Option<&str>,
) -> Step {
    let mut params = json!({
        "length": round(size[0]),
        "width": round(size[1]),
        "height": round(size[2]),
        "corner": corner.map(round),
    });
    if let Some(name) = body_name.filter(|_| creates) {
        params["body_name"] = json!(name);
    }
    if let Some(op) = op {
        params["operation"] = json!(op);
    }
    Step {
        command: "solid.box",
        params,
        creates,
        uses_sketch: false,
    }
}

pub fn cylinder_step(
    base: [f64; 3],
    diameter: f64,
    height: f64,
    axis: Option<&str>,
    op: &str,
) -> Step {
    let mut params = json!({
        "base": base.map(round),
        "diameter": round(diameter),
        "height": round(height),
        "operation": op,
    });
    if let Some(ax) = axis {
        params["axis"] = json!(ax);
    }
    Step {
        command: "solid.cylinder",
        params,
        creates: false,
        uses_sketch: false,
    }
}

pub fn cone_step(
    base: [f64; 3],
    diameter: f64,
    top_diameter: f64,
    height: f64,
    axis: Option<&str>,
    op: &str,
) -> Step {
    let mut params = json!({
        "base": base.map(round),
        "diameter": round(diameter),
        "top_diameter": round(top_diameter),
        "height": round(height),
        "operation": op,
    });
    if let Some(ax) = axis {
        params["axis"] = json!(ax);
    }
    Step {
        command: "solid.cone",
        params,
        creates: false,
        uses_sketch: false,
    }
}

/// Cuts a slot of `travel` between its end centres through a plate of `thickness`. `start` is the
/// first end centre on the plate's lower face; the slot runs along +X through a plate on Z, or
/// along +Z through a plate on X.
pub fn slot_steps(start: [f64; 3], diameter: f64, travel: f64, thickness: f64, plate_axis: &str) -> Vec<Step> {
    const OVERRUN: f64 = 1.0;
    let through = thickness + 2.0 * OVERRUN;
    let (along, across) = if plate_axis == "X" { (2, 0) } else { (0, 2) };
    let mut first = start;
    first[across] -= OVERRUN;
    let mut last = first;
    last[along] += travel;
    let mut corner = first;
    corner[1] -= diameter / 2.0;
    let mut size = [0.0, diameter, 0.0];
    size[along] = travel;
    size[across] = through;
    vec![
        cylinder_step(first, diameter, through, Some(plate_axis), "cut"),
        cylinder_step(last, diameter, through, Some(plate_axis), "cut"),
        box_step(false, None, corner, size, Some("cut")),
    ]
}
