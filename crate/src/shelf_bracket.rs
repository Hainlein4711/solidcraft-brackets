//! Shelf bracket: a shelf arm on Z = 0, a wall arm on X = 0 and a diagonal brace between them.
//!
//! The outer faces of the arms carry the shelf and touch the wall, so the screws go in from the
//! inside of the corner. The brace runs along the Y = 0 side and the screws beside it, where a
//! screwdriver reaches them straight; lying on that side the bracket prints without supports.

use serde_json::{Value, json};

use crate::common::{PlanError, Step, boolean, box_step, cone_step, cylinder_step, field, number, round, slot_steps};
use crate::hardware::up;

const OVERRUN: f64 = 1.0;

/// Distance from the end of an arm to its outer hole.
const END: f64 = 12.0;

pub const BODY: &str = "Shelf bracket";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub depth: f64,
    pub height: f64,
    pub width: f64,
    pub thickness: f64,
    pub brace_thickness: f64,
    pub hole_diameter: f64,
    /// How far a screw can move along its arm; 0 for round holes.
    pub slot_travel: f64,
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

    let slotted = boolean(params, "slotted", false)?;
    let slot_travel = number(params, "slot_travel", 10.0, (2.0, 50.0))?;

    let r = Request {
        depth,
        height,
        width,
        thickness,
        brace_thickness,
        hole_diameter,
        slot_travel: if slotted { slot_travel } else { 0.0 },
        // A sunk head would lock the screw in one place of the slot.
        countersink: countersink && !slotted,
    };
    let min_width = brace_thickness + head(&r) + 1.0;
    if width < min_width {
        return Err(field(
            "width",
            format!("must be at least {} mm so the screws fit beside the brace", up(min_width)),
        ));
    }
    // The shelf arm has two slots, the wall arm one slot and one round hole.
    let room = |arm: f64| arm - END - inner_hole(&r, arm) - hole_diameter - 4.0;
    let max_travel = (room(depth) / 2.0).min(room(height));
    if r.slot_travel > max_travel {
        return Err(field(
            "slot_travel",
            format!("must be at most {} mm for these arms", (max_travel * 10.0).floor() / 10.0),
        ));
    }
    Ok(r)
}

/// Room a screw head needs on an arm.
fn head(r: &Request) -> f64 {
    if r.countersink { 2.0 * r.hole_diameter } else { r.hole_diameter + 4.0 }
}

/// The hole near the corner, from the outer corner along an arm of this length.
fn inner_hole(r: &Request, arm: f64) -> f64 {
    let t = r.thickness;
    round(t + ((arm - t - 10.0) * 0.28).max(head(r) / 2.0 + 1.0))
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let t = r.thickness;
    let w = r.width;
    let bt = r.brace_thickness;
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
    out.push(Step {
        command: "sketch.create",
        params: json!({
            "plane": {
                "origin": [round(origin_x + t), 0.0, t],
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

    // Mounting holes beside the brace: two in each arm.
    let cy = round((bt + w) / 2.0);
    let d = r.hole_diameter;
    let travel = r.slot_travel;
    let inner = inner_hole(r, r.depth);
    let outer = r.depth - END;
    if travel > 0.0 {
        for x in [inner, outer - travel] {
            out.extend(slot_steps([origin_x + x, cy, 0.0], d, travel, t, "Z"));
        }
    } else {
        out.extend(hole(r, [origin_x + inner, cy, 0.0], "Z"));
        out.extend(hole(r, [origin_x + outer, cy, 0.0], "Z"));
    }
    let inner = inner_hole(r, r.height);
    if travel > 0.0 {
        out.extend(slot_steps([origin_x, cy, inner], d, travel, t, "X"));
    } else {
        out.extend(hole(r, [origin_x, cy, inner], "X"));
    }
    // This one stays round, so a loaded shelf cannot slide down the wall.
    out.extend(hole(r, [origin_x, cy, r.height - END], "X"));
    out
}

/// A screw hole through an arm, from `at` on its outer face, countersunk on the inside.
fn hole(r: &Request, at: [f64; 3], axis: &str) -> Vec<Step> {
    let (d, t) = (r.hole_diameter, r.thickness);
    let from = |height: f64| {
        let mut p = at;
        p[if axis == "X" { 0 } else { 2 }] += height;
        p
    };
    let mut out = vec![cylinder_step(from(-OVERRUN), d, t + 2.0 * OVERRUN, Some(axis), "cut")];
    if r.countersink {
        let depth = (d / 2.0).min(t - 1.5);
        let (h, top) = (depth + 0.1, d + 2.0 * (depth + 0.1));
        out.push(cone_step(from(t - depth), d, top, h, Some(axis), "cut"));
    }
    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "depth": r.depth,
        "height": r.height,
        "notes": [
            "Print it lying on the side with the brace (rotate 90° around X in the slicer): no supports, and the layers run along the brace.",
            "The outer faces of the arms go against the wall and the shelf; the screws go in from the inside, beside the brace.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::{Model, X, Z};

    fn err(params: Value) -> &'static str {
        let PlanError::Field { field, .. } = request(&params).unwrap_err();
        field
    }

    fn sizes() -> [Value; 5] {
        [
            json!({}),
            json!({"slotted": true}),
            json!({"depth": 60.0, "height": 60.0, "width": 15.0, "thickness": 4.0, "brace_thickness": 7.0, "hole_diameter": 3.0, "countersink": false}),
            json!({"depth": 60.0, "height": 60.0, "width": 45.0, "thickness": 15.0, "brace_thickness": 20.0, "hole_diameter": 10.0}),
            json!({"depth": 250.0, "height": 100.0, "width": 60.0, "slotted": true, "slot_travel": 20.0}),
        ]
    }

    /// Where the screws go: distances along the shelf arm and along the wall arm.
    fn screws(r: &Request) -> ([f64; 2], [f64; 2]) {
        let s = r.slot_travel;
        (
            [inner_hole(r, r.depth) + s, r.depth - END - s],
            [inner_hole(r, r.height) + s, r.height - END],
        )
    }

    /// Before 0.5.0 the brace covered the outer holes of both arms.
    #[test]
    fn a_screwdriver_reaches_every_screw_straight_from_the_inside() {
        for p in sizes() {
            let r = request(&p).unwrap();
            let m = Model::new(&steps(&r, 0.0));
            let cy = (r.brace_thickness + r.width) / 2.0;
            let e = head(&r) / 2.0;
            let (shelf, wall) = screws(&r);
            for (u, v) in [(0.0, 0.0), (e, 0.0), (-e, 0.0), (0.0, e), (0.0, -e)] {
                for x in shelf {
                    assert!(m.clear([x + u, cy + v, r.thickness + 0.01], Z, 260.0), "{p}: shelf screw {x}");
                }
                for z in wall {
                    assert!(m.clear([r.thickness + 0.01, cy + v, z + u], X, 260.0), "{p}: wall screw {z}");
                }
            }
            for x in shelf {
                assert!(m.clear([x, cy, -1.0], Z, 260.0), "{p}: no hole at {x}");
            }
            for z in wall {
                assert!(m.clear([-1.0, cy, z], X, 260.0), "{p}: no hole at {z}");
            }
        }
    }

    #[test]
    fn countersinks_open_to_the_inside() {
        let r = request(&json!({})).unwrap();
        let m = Model::new(&steps(&r, 0.0));
        let cy = (r.brace_thickness + r.width) / 2.0 + 4.0;
        let x = r.depth - END;
        assert!(m.solid([x, cy, 0.1]) && !m.solid([x, cy, r.thickness - 0.1]));
        let z = r.height - END;
        assert!(m.solid([0.1, cy, z]) && !m.solid([r.thickness - 0.1, cy, z]));
    }

    /// The outer wall screw keeps a loaded shelf from sliding.
    #[test]
    fn only_the_inner_wall_hole_is_a_slot() {
        let r = request(&json!({"slotted": true, "slot_travel": 14.0})).unwrap();
        let m = Model::new(&steps(&r, 0.0));
        let cy = (r.brace_thickness + r.width) / 2.0;
        let sizes = |at, along| -> Vec<f64> { m.gaps(at, along, 300.0).iter().map(|g| g.1 - g.0).collect() };
        let near = |got: Vec<f64>, want: [f64; 2]| {
            assert!(got.len() == 2 && got.iter().zip(want).all(|(g, w)| (g - w).abs() < 0.05), "{got:?}");
        };
        near(sizes([3.0, cy, -1.0], Z), [19.0, 5.0]);
        near(sizes([-1.0, cy, 3.0], X), [19.0, 19.0]);
    }

    #[test]
    fn rejects_inconsistent_sizes_by_field() {
        assert_eq!(err(json!({"width": 15.0})), "width");
        assert_eq!(err(json!({"depth": 60.0, "slotted": true, "slot_travel": 30.0})), "slot_travel");
        assert_eq!(err(json!({"slotted": 1})), "slotted");
        assert!(request(&json!({"depth": 60.0, "slot_travel": 30.0})).is_ok());
    }
}
