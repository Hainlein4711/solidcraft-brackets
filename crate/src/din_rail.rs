use serde_json::{Value, json};

use crate::common::{PlanError, Step, boolean, box_step, cylinder_step, field, number, round};

const OVERRUN: f64 = 1.0;
pub const BODY: &str = "DIN rail clip";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub width: f64,
    pub plate_length: f64,
    pub plate_thickness: f64,
    pub clearance: f64,
    pub hole_diameter: f64,
    pub hole_spacing: f64,
    pub release_tab: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let width = number(params, "width", 22.0, (8.0, 80.0))?;
    let plate_length = number(params, "plate_length", 54.0, (44.0, 140.0))?;
    let plate_thickness = number(params, "plate_thickness", 4.0, (2.5, 10.0))?;
    let clearance = number(params, "clearance", 0.25, (0.0, 0.8))?;
    let hole_diameter = number(params, "hole_diameter", 4.2, (0.0, 10.0))?;
    let hole_spacing = number(params, "hole_spacing", 30.0, (12.0, 120.0))?;
    let release_tab = boolean(params, "release_tab", true)?;

    if hole_diameter > 0.0 && hole_spacing > plate_length - 8.0 {
        return Err(field("hole_spacing", "too wide for plate length"));
    }

    Ok(Request {
        width,
        plate_length,
        plate_thickness,
        clearance,
        hole_diameter,
        hole_spacing,
        release_tab,
    })
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let pt = r.plate_thickness;
    let pl = r.plate_length;
    let w = r.width;
    let cy = round(pl / 2.0);
    let pocket = round(35.0 + 2.0 * r.clearance);
    let y_top = round(cy + pocket / 2.0);
    let y_bot = round(cy - pocket / 2.0);

    let mut out = vec![
        // Base mounting plate at X = origin_x .. origin_x + pt, Y = 0 .. pl, Z = 0 .. w
        box_step(true, Some(BODY), [origin_x, 0.0, 0.0], [pt, pl, w], None),
    ];

    let x_rail = round(origin_x + pt);
    // Upper fixed hook (above y_top)
    let hook_arm_t = 4.0;
    let hook_reach = 9.5;
    out.push(box_step(
        false,
        None,
        [x_rail, y_top, 0.0],
        [hook_reach, hook_arm_t, w],
        Some("join"),
    ));
    out.push(box_step(
        false,
        None,
        [round(x_rail + hook_reach - 3.0), round(y_top - 3.2), 0.0],
        [3.0, 3.2, w],
        Some("join"),
    ));

    // Lower flexible spring latch (below y_bot)
    let spring_t = 2.2;
    let latch_y = round(y_bot - spring_t - 1.5);
    let latch_reach = 9.0;
    out.push(box_step(
        false,
        None,
        [x_rail, latch_y, 0.0],
        [latch_reach, spring_t, w],
        Some("join"),
    ));
    // Upward snap catch nib at tip of latch
    out.push(box_step(
        false,
        None,
        [round(x_rail + latch_reach - 2.6), round(latch_y + spring_t), 0.0],
        [2.6, 2.8, w],
        Some("join"),
    ));

    // Optional release tab extending down (-Y)
    if r.release_tab {
        out.push(box_step(
            false,
            None,
            [round(x_rail + latch_reach - 2.4), round(latch_y - 7.0), 0.0],
            [2.4, 7.0, w],
            Some("join"),
        ));
    }

    // 2 Mounting holes through plate (axis X)
    if r.hole_diameter >= 1.5 {
        let off = round(r.hole_spacing / 2.0);
        for hy in [round(cy - off), round(cy + off)] {
            out.push(cylinder_step(
                [round(origin_x - OVERRUN), hy, round(w / 2.0)],
                r.hole_diameter,
                pt + 2.0 * OVERRUN,
                Some("X"),
                "cut",
            ));
        }
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "rail_standard": "EN 60715 TH35 (35 mm)",
        "width": r.width,
        "notes": [
            "Print flat on Z = 0 as oriented so the flexible spring latch prints with continuous perimeter layers.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_din_rail_clip() {
        let r = request(&json!({})).unwrap();
        assert_eq!(steps(&r, 0.0).len(), 8);
        assert!(request(&json!({"plate_length": 44.0, "hole_spacing": 40.0})).is_err());
    }
}
