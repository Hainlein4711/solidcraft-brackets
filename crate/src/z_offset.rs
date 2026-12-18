use serde_json::{Value, json};

use crate::common::{PlanError, Step, boolean, box_step, cylinder_step, field, integer, number, round};

const OVERRUN: f64 = 1.0;
pub const BODY: &str = "Z-offset bracket";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub lower_flange: f64,
    pub upper_flange: f64,
    pub step_height: f64,
    pub width: f64,
    pub thickness: f64,
    pub hole_diameter: f64,
    pub holes_per_flange: usize,
    pub ribs: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let lower_flange = number(params, "lower_flange", 30.0, (14.0, 150.0))?;
    let upper_flange = number(params, "upper_flange", 30.0, (14.0, 150.0))?;
    let step_height = number(params, "step_height", 20.0, (8.0, 150.0))?;
    let width = number(params, "width", 25.0, (10.0, 150.0))?;
    let thickness = number(params, "thickness", 4.5, (2.0, 15.0))?;
    let hole_diameter = number(params, "hole_diameter", 5.5, (2.0, 14.0))?;
    let holes_per_flange = integer(params, "holes_per_flange", 1, (1, 2))?;
    let ribs = boolean(params, "ribs", true)?;

    if step_height <= 2.0 * thickness {
        return Err(field("step_height", "must be greater than twice the thickness"));
    }
    if hole_diameter * holes_per_flange as f64 + 4.0 > width {
        return Err(field("hole_diameter", "too large for bracket width"));
    }

    Ok(Request {
        lower_flange,
        upper_flange,
        step_height,
        width,
        thickness,
        hole_diameter,
        holes_per_flange,
        ribs,
    })
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let t = r.thickness;
    let w = r.width;
    let mut out = vec![
        // Lower flange on Y = 0 .. t, Z = 0 .. w
        box_step(true, Some(BODY), [origin_x, 0.0, 0.0], [r.lower_flange, t, w], None),
        // Vertical riser
        box_step(
            false,
            None,
            [round(origin_x + r.lower_flange - t), t, 0.0],
            [t, round(r.step_height - 2.0 * t), w],
            Some("join"),
        ),
        // Upper flange
        box_step(
            false,
            None,
            [round(origin_x + r.lower_flange - t), round(r.step_height - t), 0.0],
            [r.upper_flange, t, w],
            Some("join"),
        ),
    ];

    // Stiffening corner ribs on Z = 0 .. rib_t and Z = w - rib_t .. w
    if r.ribs {
        let rib_t = 3.0_f64.min(w * 0.2);
        let rib_s = ((r.step_height - 2.0 * t) * 0.55).min(r.lower_flange - t - 2.0).min(r.upper_flange - t - 2.0);
        if rib_s >= 4.0 {
            for z0 in [0.0, round(w - rib_t)] {
                // Lower corner gusset
                out.push(Step {
                    command: "sketch.create",
                    params: json!({
                        "plane": {
                            "origin": [round(origin_x + r.lower_flange - t), t, z0],
                            "x_dir": [-1.0, 0.0, 0.0],
                            "y_dir": [0.0, 1.0, 0.0],
                        }
                    }),
                    creates: false,
                    uses_sketch: false,
                });
                // Normal of (-1,0,0) x (0,1,0) is -Z, so extrude in negative or use x_dir=(0,1,0), y_dir=(-1,0,0) -> +Z!
                out.pop();
                out.push(Step {
                    command: "sketch.create",
                    params: json!({
                        "plane": {
                            "origin": [round(origin_x + r.lower_flange - t), t, z0],
                            "x_dir": [0.0, 1.0, 0.0],
                            "y_dir": [-1.0, 0.0, 0.0],
                        }
                    }),
                    creates: false,
                    uses_sketch: false,
                });
                out.push(Step {
                    command: "sketch.line",
                    params: json!({ "points": [[0.0, 0.0], [rib_s, 0.0], [0.0, rib_s]], "closed": true }),
                    creates: false,
                    uses_sketch: true,
                });
                out.push(Step { command: "sketch.finish", params: json!({}), creates: false, uses_sketch: false });
                out.push(Step { command: "solid.extrude", params: json!({ "sketch": null, "distance": rib_t, "operation": "join" }), creates: false, uses_sketch: true });
            }
        }
    }

    // Mounting holes along Y
    let zs: Vec<f64> = if r.holes_per_flange == 1 {
        vec![round(w / 2.0)]
    } else {
        vec![round(w * 0.28), round(w * 0.72)]
    };
    let lx = round(origin_x + (r.lower_flange - t) * 0.45);
    let ux = round(origin_x + r.lower_flange + (r.upper_flange - t) * 0.55);
    for hz in zs {
        out.push(cylinder_step([lx, -OVERRUN, hz], r.hole_diameter, t + 2.0 * OVERRUN, Some("Y"), "cut"));
        out.push(cylinder_step([ux, round(r.step_height - t - OVERRUN), hz], r.hole_diameter, t + 2.0 * OVERRUN, Some("Y"), "cut"));
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "step_height": r.step_height,
        "notes": [
            "Print flat on Z = 0 as oriented for full layer strength around both bends.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_z_offset() {
        let r = request(&json!({})).unwrap();
        assert!(!steps(&r, 0.0).is_empty());
        assert!(request(&json!({"step_height": 6.0, "thickness": 4.0})).is_err());
    }
}
