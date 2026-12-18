use serde_json::{Value, json};

use crate::common::{PlanError, Step, box_step, choice, cylinder_step, field, number, round};

const OVERRUN: f64 = 1.0;
pub const BODY: &str = "U-saddle clamp";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub profile: String,
    pub inner_width: f64,
    pub inner_height: f64,
    pub strap_width: f64,
    pub thickness: f64,
    pub flange_length: f64,
    pub hole_diameter: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let profile = choice(params, "profile", "round", &["round", "rect"])?;
    let inner_width = number(params, "inner_width", 25.0, (8.0, 150.0))?;
    let inner_height = number(params, "inner_height", 25.0, (8.0, 150.0))?;
    let strap_width = number(params, "strap_width", 20.0, (8.0, 80.0))?;
    let thickness = number(params, "thickness", 4.0, (2.0, 12.0))?;
    let flange_length = number(params, "flange_length", 18.0, (10.0, 60.0))?;
    let hole_diameter = number(params, "hole_diameter", 5.5, (2.5, 14.0))?;

    if hole_diameter >= strap_width - 4.0 {
        return Err(field("hole_diameter", "too large for strap width"));
    }

    Ok(Request {
        profile,
        inner_width,
        inner_height,
        strap_width,
        thickness,
        flange_length,
        hole_diameter,
    })
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let t = r.thickness;
    let sw = r.strap_width;
    let fl = r.flange_length;
    let iw = r.inner_width;
    let mut out = Vec::new();

    if r.profile == "round" {
        let od = round(iw + 2.0 * t);
        let cx = round(origin_x + fl + od / 2.0);
        let cy = round(iw / 2.0);
        // Outer arch cylinder
        let mut first = cylinder_step([cx, cy, 0.0], od, sw, None, "new");
        first.params["body_name"] = json!(BODY);
        if let Some(o) = first.params.as_object_mut() {
            o.remove("operation");
        }
        first.creates = true;
        out.push(first);
        // Left & right legs down to Y = 0
        out.push(box_step(false, None, [round(cx - od / 2.0), 0.0, 0.0], [od, cy, sw], Some("join")));
        // Left & right mounting flanges (overlapping 1 mm into the legs for solid join)
        out.push(box_step(false, None, [origin_x, 0.0, 0.0], [fl + 1.0, t, sw], Some("join")));
        out.push(box_step(false, None, [round(cx + od / 2.0 - 1.0), 0.0, 0.0], [fl + 1.0, t, sw], Some("join")));
        // Cut pipe bore + bottom opening (clear full bottom half of outer cylinder below Y = 0)
        let cut_y0 = round(cy - od / 2.0 - OVERRUN);
        out.push(cylinder_step([cx, cy, -OVERRUN], iw, sw + 2.0 * OVERRUN, None, "cut"));
        out.push(box_step(false, None, [round(cx - iw / 2.0), cut_y0, -OVERRUN], [iw, round(cy - cut_y0 + OVERRUN), sw + 2.0 * OVERRUN], Some("cut")));
        // Bolt holes
        out.push(cylinder_step([round(origin_x + fl * 0.45), -OVERRUN, round(sw / 2.0)], r.hole_diameter, t + 2.0 * OVERRUN, Some("Y"), "cut"));
        out.push(cylinder_step([round(cx + od / 2.0 + fl * 0.55), -OVERRUN, round(sw / 2.0)], r.hole_diameter, t + 2.0 * OVERRUN, Some("Y"), "cut"));
    } else {
        let ih = r.inner_height;
        let outer_w = round(iw + 2.0 * t);
        // Left flange
        out.push(box_step(true, Some(BODY), [origin_x, 0.0, 0.0], [fl, t, sw], None));
        // Left vertical wall
        out.push(box_step(false, None, [round(origin_x + fl), 0.0, 0.0], [t, round(ih + t), sw], Some("join")));
        // Top bridge
        out.push(box_step(false, None, [round(origin_x + fl), ih, 0.0], [outer_w, t, sw], Some("join")));
        // Right vertical wall
        out.push(box_step(false, None, [round(origin_x + fl + t + iw), 0.0, 0.0], [t, round(ih + t), sw], Some("join")));
        // Right flange
        out.push(box_step(false, None, [round(origin_x + fl + outer_w), 0.0, 0.0], [fl, t, sw], Some("join")));
        // Bolt holes
        out.push(cylinder_step([round(origin_x + fl * 0.45), -OVERRUN, round(sw / 2.0)], r.hole_diameter, t + 2.0 * OVERRUN, Some("Y"), "cut"));
        out.push(cylinder_step([round(origin_x + fl + outer_w + fl * 0.55), -OVERRUN, round(sw / 2.0)], r.hole_diameter, t + 2.0 * OVERRUN, Some("Y"), "cut"));
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "profile": r.profile,
        "inner_width": r.inner_width,
        "strap_width": r.strap_width,
        "notes": [
            "Print flat on Z = 0 as oriented for continuous perimeter strength along the saddle.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_round_and_rect_saddles() {
        let r1 = request(&json!({"profile": "round"})).unwrap();
        assert_eq!(steps(&r1, 0.0).len(), 8);
        let r2 = request(&json!({"profile": "rect", "inner_width": 30.0, "inner_height": 20.0})).unwrap();
        assert_eq!(steps(&r2, 0.0).len(), 7);
    }
}
