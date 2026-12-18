use serde_json::{Value, json};

use crate::common::{PlanError, Step, boolean, box_step, choice, cone_step, cylinder_step, field, integer, number, round};

const OVERRUN: f64 = 1.0;
pub const BODY: &str = "L-bracket";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub leg_a: f64,
    pub leg_b: f64,
    pub width: f64,
    pub thickness: f64,
    pub gussets: String,
    pub gusset_thickness: f64,
    pub gusset_size: f64,
    pub hole_diameter: f64,
    pub holes_per_leg: usize,
    pub slotted: bool,
    pub countersink: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let leg_a = number(params, "leg_a", 50.0, (18.0, 200.0))?;
    let leg_b = number(params, "leg_b", 50.0, (18.0, 200.0))?;
    let width = number(params, "width", 25.0, (12.0, 150.0))?;
    let thickness = number(params, "thickness", 5.0, (2.0, 15.0))?;
    let gussets = choice(params, "gussets", "double", &["none", "center", "double"])?;
    let gusset_thickness = number(params, "gusset_thickness", 4.0, (2.0, 12.0))?;
    let raw_g = number(params, "gusset_size", 0.0, (0.0, 150.0))?;
    let hole_diameter = number(params, "hole_diameter", 5.5, (2.0, 16.0))?;
    let holes_per_leg = integer(params, "holes_per_leg", 1, (1, 3))?;
    let slotted = boolean(params, "slotted", false)?;
    let countersink = boolean(params, "countersink", true)?;

    let min_leg = leg_a.min(leg_b);
    if min_leg < thickness + hole_diameter + 6.0 {
        return Err(field("leg_a", "legs are too short for thickness and hole diameter"));
    }
    if hole_diameter * holes_per_leg as f64 + 4.0 * holes_per_leg as f64 > width {
        return Err(field("hole_diameter", "too large for bracket width and hole count"));
    }

    let max_g = round(min_leg - thickness - 2.0);
    let gusset_size = if raw_g == 0.0 {
        round((min_leg * 0.6).min(max_g))
    } else if raw_g > max_g {
        return Err(field("gusset_size", format!("must be at most {max_g} mm")));
    } else {
        raw_g
    };

    Ok(Request {
        leg_a,
        leg_b,
        width,
        thickness,
        gussets,
        gusset_thickness,
        gusset_size,
        hole_diameter,
        holes_per_leg,
        slotted,
        countersink,
    })
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let t = r.thickness;
    let w = r.width;
    let mut out = vec![
        box_step(true, Some(BODY), [origin_x, 0.0, 0.0], [r.leg_a, w, t], None),
        box_step(
            false,
            None,
            [origin_x, 0.0, t],
            [t, w, round(r.leg_b - t)],
            Some("join"),
        ),
    ];

    // Gussets
    let ys: Vec<f64> = match r.gussets.as_str() {
        "center" => vec![round((w - r.gusset_thickness) / 2.0)],
        "double" => vec![0.0, round(w - r.gusset_thickness)],
        _ => Vec::new(),
    };
    if r.gusset_size >= 4.0 {
        for y_pos in ys {
            out.push(Step {
                command: "sketch.create",
                params: json!({
                    "plane": {
                        "origin": [round(origin_x + t), y_pos, t],
                        "x_dir": [0.0, 0.0, 1.0],
                        "y_dir": [1.0, 0.0, 0.0],
                    }
                }),
                creates: false,
                uses_sketch: false,
            });
            out.push(Step {
                command: "sketch.line",
                params: json!({
                    "points": [[0.0, 0.0], [r.gusset_size, 0.0], [0.0, r.gusset_size]],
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
                    "sketch": null,
                    "distance": r.gusset_thickness,
                    "operation": "join"
                }),
                creates: false,
                uses_sketch: true,
            });
        }
    }

    // Hole Y positions
    let hole_ys: Vec<f64> = if r.holes_per_leg == 1 {
        vec![round(w / 2.0)]
    } else {
        let margin = (r.gusset_thickness + r.hole_diameter * 0.8 + 3.0).min(w * 0.25);
        let span = w - 2.0 * margin;
        (0..r.holes_per_leg)
            .map(|i| round(margin + i as f64 * span / (r.holes_per_leg - 1) as f64))
            .collect()
    };

    let slot_travel = if r.slotted {
        ((r.leg_a.min(r.leg_b) - t) * 0.22).clamp(4.0, 10.0)
    } else {
        0.0
    };
    let hx = round(origin_x + t + (r.leg_a - t) * 0.62);
    let hz = round(t + (r.leg_b - t) * 0.62);
    let cs_d = (t * 0.45).min(r.hole_diameter * 0.5);

    for hy in hole_ys {
        if slot_travel > 0.0 {
            let half = slot_travel / 2.0;
            out.push(cylinder_step([round(hx - half), hy, -OVERRUN], r.hole_diameter, t + 2.0 * OVERRUN, None, "cut"));
            out.push(cylinder_step([round(hx + half), hy, -OVERRUN], r.hole_diameter, t + 2.0 * OVERRUN, None, "cut"));
            out.push(box_step(false, None, [round(hx - half), round(hy - r.hole_diameter / 2.0), -OVERRUN], [slot_travel, r.hole_diameter, t + 2.0 * OVERRUN], Some("cut")));

            out.push(cylinder_step([round(origin_x - OVERRUN), hy, round(hz - half)], r.hole_diameter, t + 2.0 * OVERRUN, Some("X"), "cut"));
            out.push(cylinder_step([round(origin_x - OVERRUN), hy, round(hz + half)], r.hole_diameter, t + 2.0 * OVERRUN, Some("X"), "cut"));
            out.push(box_step(false, None, [round(origin_x - OVERRUN), round(hy - r.hole_diameter / 2.0), round(hz - half)], [t + 2.0 * OVERRUN, r.hole_diameter, slot_travel], Some("cut")));
        } else {
            out.push(cylinder_step([hx, hy, -OVERRUN], r.hole_diameter, t + 2.0 * OVERRUN, None, "cut"));
            out.push(cylinder_step([round(origin_x - OVERRUN), hy, hz], r.hole_diameter, t + 2.0 * OVERRUN, Some("X"), "cut"));
            if r.countersink && cs_d >= 0.6 {
                out.push(cone_step([hx, hy, round(t - cs_d)], r.hole_diameter, round(r.hole_diameter + 2.0 * (cs_d + 0.3)), round(cs_d + 0.3), None, "cut"));
                out.push(cone_step([round(origin_x + t - cs_d), hy, hz], r.hole_diameter, round(r.hole_diameter + 2.0 * (cs_d + 0.3)), round(cs_d + 0.3), Some("X"), "cut"));
            }
        }
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "leg_a": r.leg_a,
        "leg_b": r.leg_b,
        "width": r.width,
        "gussets": r.gussets,
        "notes": [
            "Print on its side (Y-axis vertical) for maximum bending strength across the corner and gussets.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_builds_l_bracket() {
        let r = request(&json!({"gussets": "double", "holes_per_leg": 1})).unwrap();
        assert!(!steps(&r, 0.0).is_empty());
        let r2 = request(&json!({"gussets": "center", "slotted": true, "holes_per_leg": 2})).unwrap();
        assert!(!steps(&r2, 0.0).is_empty());
        assert!(request(&json!({"leg_a": 10.0})).is_err());
        assert!(request(&json!({"width": 12.0, "hole_diameter": 12.0})).is_err());
    }
}
