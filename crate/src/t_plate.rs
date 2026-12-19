use serde_json::{Value, json};

use crate::common::{
    PlanError, Step, boolean, box_step, choice, cone_step, cylinder_step, field, integer, number,
    round,
};

const OVERRUN: f64 = 1.0;

pub const BODY: &str = "Joining plate";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub shape: String,
    pub arm_length: f64,
    pub arm_width: f64,
    pub thickness: f64,
    pub hole_diameter: f64,
    pub holes_per_arm: usize,
    pub slotted: bool,
    pub countersink: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let shape = choice(params, "shape", "t-plate", &["t-plate", "l-plate", "straight"])?;
    let arm_length = number(params, "arm_length", 60.0, (25.0, 200.0))?;
    let arm_width = number(params, "arm_width", 20.0, (10.0, 60.0))?;
    let thickness = number(params, "thickness", 4.0, (2.0, 12.0))?;
    let hole_diameter = number(params, "hole_diameter", 4.5, (2.0, 14.0))?;
    let holes_per_arm = integer(params, "holes_per_arm", 2, (1, 3))?;
    let slotted = boolean(params, "slotted", false)?;
    let countersink = boolean(params, "countersink", true)?;

    if hole_diameter >= arm_width - 3.0 {
        return Err(field("hole_diameter", "must leave at least 1.5 mm side margin on arm_width"));
    }

    Ok(Request {
        shape,
        arm_length,
        arm_width,
        thickness,
        hole_diameter,
        holes_per_arm,
        slotted,
        countersink,
    })
}

fn push_hole_or_slot(
    out: &mut Vec<Step>,
    cx: f64,
    cy: f64,
    slot_along_x: bool,
    r: &Request,
) {
    let t = r.thickness;
    let hole_d = r.hole_diameter;
    let slot_half = 2.5;
    if r.slotted {
        let (dx, dy) = if slot_along_x { (slot_half, 0.0) } else { (0.0, slot_half) };
        out.push(cylinder_step(
            [round(cx - dx), round(cy - dy), -OVERRUN],
            hole_d,
            round(t + 2.0 * OVERRUN),
            None,
            "cut",
        ));
        out.push(cylinder_step(
            [round(cx + dx), round(cy + dy), -OVERRUN],
            hole_d,
            round(t + 2.0 * OVERRUN),
            None,
            "cut",
        ));
        let (bx, by, bl, bw) = if slot_along_x {
            (round(cx - slot_half), round(cy - hole_d / 2.0), 2.0 * slot_half, hole_d)
        } else {
            (round(cx - hole_d / 2.0), round(cy - slot_half), hole_d, 2.0 * slot_half)
        };
        out.push(box_step(false, None, [bx, by, -OVERRUN], [bl, bw, round(t + 2.0 * OVERRUN)], Some("cut")));
    } else {
        out.push(cylinder_step(
            [round(cx), round(cy), -OVERRUN],
            hole_d,
            round(t + 2.0 * OVERRUN),
            None,
            "cut",
        ));
        if r.countersink {
            let csk_d = round(hole_d + 3.4);
            let csk_h = round((t * 0.45).clamp(1.2, 3.0));
            out.push(cone_step(
                [round(cx), round(cy), round(t - csk_h)],
                hole_d,
                csk_d,
                round(csk_h + 0.1),
                None,
                "cut",
            ));
        }
    }
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let al = r.arm_length;
    let aw = r.arm_width;
    let t = r.thickness;
    let mut out = Vec::new();
    let mut hole_specs: Vec<(f64, f64, bool)> = Vec::new();

    match r.shape.as_str() {
        "straight" => {
            let total_l = round(al * 2.0);
            out.push(box_step(true, Some(BODY), [origin_x, 0.0, 0.0], [total_l, aw, t], None));
            let n = r.holes_per_arm * 2;
            let margin = (al * 0.2).max(r.hole_diameter + 4.0);
            let span = (total_l - 2.0 * margin).max(1.0);
            for i in 0..n {
                let frac = if n == 1 { 0.5 } else { i as f64 / (n - 1) as f64 };
                hole_specs.push((round(origin_x + margin + frac * span), round(aw / 2.0), true));
            }
        }
        "l-plate" => {
            out.push(box_step(true, Some(BODY), [origin_x, 0.0, 0.0], [al, aw, t], None));
            out.push(box_step(
                false,
                None,
                [origin_x, aw, 0.0],
                [aw, round(al - aw), t],
                Some("join"),
            ));
            // Corner hole
            hole_specs.push((round(origin_x + aw / 2.0), round(aw / 2.0), true));
            // X arm holes
            let start_x = aw + (al - aw) * 0.35;
            let end_x = al - (r.hole_diameter + 4.0).max(8.0);
            for i in 0..r.holes_per_arm {
                let frac = if r.holes_per_arm == 1 { 0.5 } else { i as f64 / (r.holes_per_arm - 1) as f64 };
                let hx = round(origin_x + start_x + frac * (end_x - start_x).max(0.0));
                hole_specs.push((hx, round(aw / 2.0), true));
            }
            // Y arm holes
            for i in 0..r.holes_per_arm {
                let frac = if r.holes_per_arm == 1 { 0.5 } else { i as f64 / (r.holes_per_arm - 1) as f64 };
                let hy = round(start_x + frac * (end_x - start_x).max(0.0));
                hole_specs.push((round(origin_x + aw / 2.0), hy, false));
            }
        }
        _ => {
            // t-plate: crossbar along X (total width 2*al - aw), stem along +Y
            let cross_l = round(al * 2.0 - aw);
            out.push(box_step(true, Some(BODY), [origin_x, 0.0, 0.0], [cross_l, aw, t], None));
            let stem_x = round(origin_x + (cross_l - aw) / 2.0);
            out.push(box_step(
                false,
                None,
                [stem_x, aw, 0.0],
                [aw, round(al - aw), t],
                Some("join"),
            ));
            // Center junction hole
            let cx = round(origin_x + cross_l / 2.0);
            hole_specs.push((cx, round(aw / 2.0), true));
            // Left and right crossbar arms
            let arm_free = al - aw;
            let offset_start = aw * 0.5 + (arm_free * 0.35).max(8.0);
            let offset_end = (cross_l / 2.0) - (r.hole_diameter + 4.0).max(8.0);
            for i in 0..r.holes_per_arm {
                let frac = if r.holes_per_arm == 1 { 0.5 } else { i as f64 / (r.holes_per_arm - 1) as f64 };
                let dx = round(offset_start + frac * (offset_end - offset_start).max(0.0));
                hole_specs.push((round(cx - dx), round(aw / 2.0), true));
                hole_specs.push((round(cx + dx), round(aw / 2.0), true));
            }
            // Y stem holes
            let sy0 = aw + (arm_free * 0.35).max(8.0);
            let sy1 = al - (r.hole_diameter + 4.0).max(8.0);
            for i in 0..r.holes_per_arm {
                let frac = if r.holes_per_arm == 1 { 0.5 } else { i as f64 / (r.holes_per_arm - 1) as f64 };
                let hy = round(sy0 + frac * (sy1 - sy0).max(0.0));
                hole_specs.push((cx, hy, false));
            }
        }
    }

    for (hx, hy, along_x) in hole_specs {
        push_hole_or_slot(&mut out, hx, hy, along_x, r);
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "shape": r.shape,
        "arm_length": r.arm_length,
        "thickness": r.thickness,
        "notes": [
            "Flat joining plate prints flat on Z = 0 without supports.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_t_plate_variants() {
        for shape in ["t-plate", "l-plate", "straight"] {
            let r = request(&json!({"shape": shape})).unwrap();
            let s = steps(&r, 0.0);
            assert!(s[0].creates);
        }
    }
}
