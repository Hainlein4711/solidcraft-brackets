use serde_json::{Value, json};

use crate::common::{PlanError, Step, boolean, box_step, cylinder_step, field, number, round};

const OVERRUN: f64 = 1.0;
/// EN 60715 TH35.
const DIN_RAIL_WIDTH: f64 = 35.0;
/// Where the front of the rail sits, measured from the plate. The latch arm bends behind it.
const RAIL_FRONT: f64 = 6.5;
/// Room for the rail flange, 1.0 mm (TH35-7.5) or 1.5 mm (TH35-15) thick, without the fit clearance.
const FLANGE_SLOT: f64 = 1.3;
const HOOK_POST: f64 = 4.0;
const LATCH_JAW: f64 = 3.0;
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
    let plate_length = number(params, "plate_length", 70.0, (44.0, 140.0))?;
    let plate_thickness = number(params, "plate_thickness", 4.0, (2.5, 10.0))?;
    let clearance = number(params, "clearance", 0.25, (0.0, 0.8))?;
    let hole_diameter = number(params, "hole_diameter", 4.2, (0.0, 10.0))?;
    let hole_spacing = number(params, "hole_spacing", 58.0, (12.0, 120.0))?;
    let release_tab = boolean(params, "release_tab", true)?;

    if hole_diameter > 0.0 && hole_spacing > plate_length - 8.0 {
        return Err(field("hole_spacing", "too wide for plate length"));
    }
    // The clip covers the plate over the rail width and its hooks; screws go in beside it.
    let clip = 2.0 * (DIN_RAIL_WIDTH / 2.0 + clearance + HOOK_POST);
    if hole_diameter >= 1.5 && hole_spacing < clip + 2.0 * hole_diameter {
        return Err(field(
            "hole_spacing",
            format!(
                "must be at least {} so the screws clear the rail clip",
                round(clip + 2.0 * hole_diameter)
            ),
        ));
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
    let half = DIN_RAIL_WIDTH / 2.0 + r.clearance;

    let mut out = vec![
        // Base mounting plate at X = origin_x .. origin_x + pt, Y = 0 .. pl, Z = 0 .. w
        box_step(true, Some(BODY), [origin_x, 0.0, 0.0], [pt, pl, w], None),
    ];

    // u runs along +Y from the middle of the rail, v out of the plate.
    let block = |u0: f64, u1: f64, v0: f64, v1: f64| {
        box_step(
            false,
            None,
            [round(origin_x + pt + v0), round(cy + u0), 0.0],
            [round(v1 - v0), round(u1 - u0), w],
            Some("join"),
        )
    };
    let slot = RAIL_FRONT + FLANGE_SLOT + r.clearance;
    let root = -8.0;
    let nib_end = -DIN_RAIL_WIDTH / 2.0 + 1.05;
    out.extend([
        // Upper fixed hook: the post and its lip behind the rail flange.
        block(half, half + HOOK_POST, 0.0, slot + 3.0),
        block(half - 3.2, half + 0.5, slot, slot + 3.0),
        // Pad the rail rests on, and the finger under its lower flange.
        block(root, half + 0.5, 0.0, RAIL_FRONT),
        block(-half + 0.6, root + 0.5, 3.9, RAIL_FRONT),
        // Lower spring latch: an arm along the plate, the jaw and its nib. The nib is round
        // outside, so the rail pushes it aside.
        block(-half - 0.5, root + 0.5, 1.2, 2.6),
        block(-half - LATCH_JAW, -half, 1.2, slot + 2.5),
        block(-half - 0.5, nib_end, slot, slot + 1.25),
        cylinder_step(
            [round(origin_x + pt + slot + 1.25), round(cy + nib_end - 1.25), 0.0],
            2.5,
            w,
            None,
            "join",
        ),
    ]);

    // Optional release tab extending down (-Y): pressing it towards the plate opens the latch.
    if r.release_tab {
        out.push(block(-half - LATCH_JAW - 3.0, -half - LATCH_JAW + 0.5, slot + 0.1, slot + 2.5));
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
        assert_eq!(steps(&r, 0.0).iter().filter(|s| s.creates).count(), 1);
        assert!(request(&json!({"plate_length": 44.0, "hole_spacing": 40.0})).is_err());
    }
}

#[cfg(test)]
mod function_tests {
    use super::*;
    use crate::probe::{Model, X, Y};

    /// EN 60715 TH35-7.5: flanges 1 mm thick, front face 7.5 mm above the mounting surface.
    #[test]
    fn th35_rail_is_held_without_rattling_or_hitting_the_wall() {
        for p in [
            json!({}),
            json!({"clearance": 0.0}),
            json!({"clearance": 0.8, "plate_length": 44.0, "hole_diameter": 0.0, "width": 8.0, "release_tab": false}),
        ] {
            let r = request(&p).unwrap();
            let m = Model::new(&steps(&r, 0.0));
            let cy = r.plate_length / 2.0;
            let mut fronts = Vec::new();
            for u in [-16.8, 16.8] {
                let from = [0.0, cy + u, 2.0];
                let (front, lip) = *m.gaps(from, X, 40.0).last().unwrap();
                assert!((1.05..=2.4).contains(&(lip - front)), "{p} at {u}: slot {}", lip - front);
                let end = m.runs(from, X, 40.0).last().unwrap().1;
                assert!(end - front <= 7.0, "{p} at {u}: reaches {} mm behind the rail front", end - front);
                fronts.push(front);
            }
            assert!((fronts[0] - fronts[1]).abs() < 0.05, "{p}: rail sits crooked {fronts:?}");
            assert!(m.clear([fronts[0] + 0.5, cy - 17.49, 2.0], Y, 34.97), "{p}: rail does not fit");
        }
    }

    /// The latch hangs on an arm that runs along the plate and can bend.
    #[test]
    fn latch_arm_can_bend() {
        let r = request(&json!({})).unwrap();
        let m = Model::new(&steps(&r, 0.0));
        let cy = r.plate_length / 2.0;
        let arm = |u: f64| {
            let runs = m.runs([0.003, cy - u, 2.0], X, 40.0);
            runs.iter().any(|(a, b)| *a > r.plate_thickness + 0.9 && (1.0..=1.8).contains(&(b - a)))
        };
        let length = (0..200).filter(|i| arm(f64::from(*i) * 0.1)).count() as f64 * 0.1;
        assert!(length >= 8.0, "free arm length {length}");
    }

    /// Mounting screws can be put in from the rail side.
    #[test]
    fn screw_heads_are_reachable() {
        let r = request(&json!({})).unwrap();
        let m = Model::new(&steps(&r, 0.0));
        let cy = r.plate_length / 2.0;
        for y in [cy - r.hole_spacing / 2.0, cy + r.hole_spacing / 2.0] {
            for (dy, dz) in [(0.0, 0.0), (3.5, 0.0), (-3.5, 0.0), (0.0, 3.5), (0.0, -3.5)] {
                assert!(m.clear([r.plate_thickness + 0.01, y + dy, r.width / 2.0 + dz], X, 30.0), "screw at {y}");
            }
        }
    }
}
