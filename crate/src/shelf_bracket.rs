use serde_json::{Value, json};

use crate::common::{PlanError, Step, boolean, box_step, cone_step, cylinder_step, field, number, round};

const OVERRUN: f64 = 1.0;

pub const BODY: &str = "Shelf bracket";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub depth: f64,
    pub height: f64,
    pub width: f64,
    pub thickness: f64,
    pub brace_thickness: f64,
    pub hole_diameter: f64,
    pub countersink: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let depth = number(params, "depth", 140.0, (60.0, 250.0))?;
    let height = number(params, "height", 120.0, (60.0, 250.0))?;
    let width = number(params, "width", 25.0, (15.0, 60.0))?;
    let thickness = number(params, "thickness", 6.0, (4.0, 15.0))?;
    let brace_thickness = number(params, "brace_thickness", 8.0, (4.0, 20.0))?;
    let hole_diameter = number(params, "hole_diameter", 5.0, (3.0, 10.0))?;
    let countersink = boolean(params, "countersink", true)?;

    if hole_diameter >= width - 4.0 {
        return Err(field("hole_diameter", "must leave at least 2 mm side margin on width"));
    }

    Ok(Request {
        depth,
        height,
        width,
        thickness,
        brace_thickness,
        hole_diameter,
        countersink,
    })
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let t = r.thickness;
    let w = r.width;
    let bt = r.brace_thickness.min(w);
    let mut out = vec![
        // Horizontal shelf arm on Z = 0
        box_step(true, Some(BODY), [origin_x, 0.0, 0.0], [r.depth, w, t], None),
        // Vertical wall arm at X = origin_x
        box_step(
            false,
            None,
            [origin_x, 0.0, t],
            [t, w, round(r.height - t)],
            Some("join"),
        ),
    ];

    // Diagonal brace strut (open triangle rib via sketch + extrude on XZ plane)
    let span_x = round(r.depth - t - 10.0);
    let span_z = round(r.height - t - 10.0);
    let strut_w = 14.0_f64.min(span_x * 0.25).min(span_z * 0.25).max(8.0);
    let y0 = round((w - bt) / 2.0);
    out.push(Step {
        command: "sketch.create",
        params: json!({
            "plane": {
                "origin": [round(origin_x + t), y0, t],
                "x_dir": [1.0, 0.0, 0.0],
                "y_dir": [0.0, 0.0, 1.0],
            }
        }),
        creates: false,
        uses_sketch: false,
    });
    out.push(Step {
        command: "sketch.line",
        params: json!({
            "points": [
                [round(span_x - strut_w), 0.0],
                [span_x, 0.0],
                [0.0, span_z],
                [0.0, round(span_z - strut_w)],
            ],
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
            "distance": bt,
            "direction": "negative",
            "operation": "join"
        }),
        creates: false,
        uses_sketch: true,
    });

    // Mounting holes (2 on shelf arm, 2 on wall arm)
    let cy = round(w / 2.0);
    let csk_d = round(r.hole_diameter + 3.6);
    let csk_h = round((t * 0.45).clamp(1.2, 3.0));

    for hx_off in [round(t + span_x * 0.28), round(r.depth - 12.0)] {
        let hx = round(origin_x + hx_off);
        out.push(cylinder_step(
            [hx, cy, -OVERRUN],
            r.hole_diameter,
            round(t + 2.0 * OVERRUN),
            None,
            "cut",
        ));
        if r.countersink {
            out.push(cone_step(
                [hx, cy, -0.1],
                csk_d,
                r.hole_diameter,
                round(csk_h + 0.1),
                None,
                "cut",
            ));
        }
    }

    for hz in [round(t + span_z * 0.28), round(r.height - 12.0)] {
        out.push(cylinder_step(
            [round(origin_x - OVERRUN), cy, hz],
            r.hole_diameter,
            round(t + 2.0 * OVERRUN),
            Some("x"),
            "cut",
        ));
        if r.countersink {
            out.push(cone_step(
                [round(origin_x + t - csk_h), cy, hz],
                r.hole_diameter,
                csk_d,
                round(csk_h + 0.1),
                Some("x"),
                "cut",
            ));
        }
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "depth": r.depth,
        "height": r.height,
        "notes": [
            "Print flat on its side (rotate 90° around X in the slicer) for maximum layer strength along the diagonal strut.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_shelf_bracket() {
        let r = request(&json!({"depth": 140.0, "height": 120.0})).unwrap();
        let s = steps(&r, 0.0);
        assert!(s[0].creates);
        assert!(s.len() >= 10);
    }
}
