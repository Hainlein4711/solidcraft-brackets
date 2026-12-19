use serde_json::{Value, json};

use crate::common::{
    PlanError, Step, boolean, box_step, cone_step, cylinder_step, field, number, round,
};

const OVERRUN: f64 = 1.0;

pub const BODY: &str = "Corner brace";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub size: f64,
    pub thickness: f64,
    pub hole_diameter: f64,
    pub countersink: bool,
    pub ribs: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let size = number(params, "size", 45.0, (25.0, 150.0))?;
    let thickness = number(params, "thickness", 5.0, (2.0, 15.0))?;
    let hole_diameter = number(params, "hole_diameter", 4.5, (2.0, 12.0))?;
    let countersink = boolean(params, "countersink", true)?;
    let ribs = boolean(params, "ribs", true)?;

    if size < thickness + hole_diameter + 8.0 {
        return Err(field("size", "too small for thickness and hole diameter"));
    }

    Ok(Request {
        size,
        thickness,
        hole_diameter,
        countersink,
        ribs,
    })
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let s = r.size;
    let t = r.thickness;
    let mut out = vec![
        // Bottom XY plate
        box_step(true, Some(BODY), [origin_x, 0.0, 0.0], [s, s, t], None),
        // Back XZ plate
        box_step(false, None, [origin_x, 0.0, t], [s, t, round(s - t)], Some("join")),
        // Left YZ plate
        box_step(
            false,
            None,
            [origin_x, t, t],
            [t, round(s - t), round(s - t)],
            Some("join"),
        ),
    ];

    // Optional diagonal corner stiffening ribs (45° gusset webs)
    if r.ribs && s >= t + 14.0 {
        let rib_len = round((s - t) * 0.48);
        let rib_t = round((t * 0.85).clamp(2.4, 8.0));
        // Rib between XY and XZ at center X
        out.push(Step {
            command: "sketch.create",
            params: json!({
                "plane": {
                    "origin": [round(origin_x + (s - rib_t) / 2.0), t, t],
                    "x_dir": [0.0, 0.0, 1.0],
                    "y_dir": [0.0, 1.0, 0.0],
                }
            }),
            creates: false,
            uses_sketch: false,
        });
        out.push(Step {
            command: "sketch.line",
            params: json!({
                "points": [[0.0, 0.0], [rib_len, 0.0], [0.0, rib_len]],
                "closed": true
            }),
            creates: false,
            uses_sketch: true,
        });
        out.push(Step {
            command: "sketch.finish",
            params: json!({}),
            creates: false,
            uses_sketch: false,
        });
        out.push(Step {
            command: "solid.extrude",
            params: json!({
                "distance": rib_t,
                "direction": "positive",
                "operation": "join"
            }),
            creates: false,
            uses_sketch: true,
        });
    }

    let csk_d = round(r.hole_diameter + 3.6);
    let csk_h = round((t * 0.45).clamp(1.2, 3.0));
    let pos_far = round(s * 0.68);

    // 1. Bottom XY plate hole
    let bx = round(origin_x + pos_far);
    let by = pos_far;
    out.push(cylinder_step(
        [bx, by, -OVERRUN],
        r.hole_diameter,
        round(t + 2.0 * OVERRUN),
        None,
        "cut",
    ));
    if r.countersink {
        out.push(cone_step(
            [bx, by, round(t - csk_h)],
            r.hole_diameter,
            csk_d,
            round(csk_h + 0.1),
            None,
            "cut",
        ));
    }

    // 2. Back XZ plate hole (axis = Y)
    let zx = round(origin_x + pos_far);
    let zz = pos_far;
    out.push(cylinder_step(
        [zx, -OVERRUN, zz],
        r.hole_diameter,
        round(t + 2.0 * OVERRUN),
        Some("y"),
        "cut",
    ));
    if r.countersink {
        out.push(cone_step(
            [zx, round(t - csk_h), zz],
            r.hole_diameter,
            csk_d,
            round(csk_h + 0.1),
            Some("y"),
            "cut",
        ));
    }

    // 3. Left YZ plate hole (axis = X)
    let yy = pos_far;
    let yz = pos_far;
    out.push(cylinder_step(
        [round(origin_x - OVERRUN), yy, yz],
        r.hole_diameter,
        round(t + 2.0 * OVERRUN),
        Some("x"),
        "cut",
    ));
    if r.countersink {
        out.push(cone_step(
            [round(origin_x + t - csk_h), yy, yz],
            r.hole_diameter,
            csk_d,
            round(csk_h + 0.1),
            Some("x"),
            "cut",
        ));
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "size": r.size,
        "thickness": r.thickness,
        "notes": [
            "3-axis inside corner brace prints flat on Z = 0 without supports.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_corner_brace() {
        let r = request(&json!({"size": 45.0, "ribs": true, "countersink": true})).unwrap();
        let s = steps(&r, 0.0);
        assert!(s[0].creates);
        assert!(s.len() >= 10);
    }
}
