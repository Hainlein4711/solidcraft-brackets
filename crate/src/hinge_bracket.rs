//! Hinged angle bracket: two legs that turn about a bolt and lock when it is tightened.
//!
//! The bolt runs along Y. Leg A lies on Z = 0 and points to +X; it carries two outer lugs, one
//! with a pocket for the nut. Leg B carries the middle lug. The bolt axis sits one lug radius
//! above both mounting faces, on the inside of the corner, so at 90° the faces meet in a sharp
//! outer corner and the legs also fold together completely. Everything of a leg beyond the lug
//! radius stays on the mounting side of its own axis plane, so the legs clear each other at every
//! angle from 0° to 180°.

use serde_json::{Value, json};

use crate::common::{
    PlanError, Step, boolean, box_step, choice, cone_step, cylinder_step, field, integer, number,
    round, slot_steps,
};
use crate::desk_clamp::standard_bolt_length;
use crate::hardware::{
    BOLTS, Hardware, OVERRUN, POCKET_MARGIN, Pocket, hardware, pocket, prism_y, up,
};

pub const LEG_A: &str = "Hinge bracket leg A";
pub const LEG_B: &str = "Hinge bracket leg B";
/// Material between the nut and the middle lug.
const NUT_SEAT: f64 = 3.0;
const MIN_MIDDLE_LUG: f64 = 6.0;
/// Space between the legs in the print layout.
const PRINT_SPACE: f64 = 5.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub leg_a: f64,
    pub leg_b: f64,
    pub width: f64,
    pub thickness: f64,
    pub angle: f64,
    pub print_layout: bool,
    pub bolt: String,
    pub hardware: Hardware,
    pub clearance: f64,
    pub hole_diameter: f64,
    pub holes_per_leg: usize,
    /// How far a screw can move along the leg; 0 for round holes.
    pub slot_travel: f64,
    pub countersink: bool,
}

struct Layout {
    pocket: Pocket,
    /// Lug radius, and height of the bolt axis above the mounting faces.
    lug: f64,
    /// Where the plate starts, from the bolt axis.
    plate: f64,
    /// Where the 45° ribs behind the lugs end, from the bolt axis.
    rib: f64,
    outer_lug: f64,
    middle_lug: f64,
}

fn layout(r: &Request) -> Layout {
    let pocket = pocket(&r.hardware, r.clearance);
    let lug = (pocket.corners / 2.0 + POCKET_MARGIN).max(r.thickness + 2.0);
    let plate = lug + r.clearance;
    let outer_lug = pocket.height + NUT_SEAT;
    Layout {
        pocket,
        lug,
        plate,
        rib: plate + lug - r.thickness,
        outer_lug,
        middle_lug: r.width - 2.0 * (outer_lug + r.clearance),
    }
}

/// Room a screw head needs on the leg.
fn head(r: &Request) -> f64 {
    if r.countersink { 2.0 * r.hole_diameter } else { r.hole_diameter + 4.0 }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let bolt = choice(params, "bolt", "m5", &BOLTS)?;
    let hardware = hardware(&bolt).ok_or_else(|| field("bolt", "unknown size"))?;
    let slotted = boolean(params, "slotted", false)?;
    let slot_travel = number(params, "slot_travel", 8.0, (2.0, 50.0))?;
    let r = Request {
        leg_a: number(params, "leg_a", 50.0, (20.0, 200.0))?,
        leg_b: number(params, "leg_b", 50.0, (20.0, 200.0))?,
        width: number(params, "width", 40.0, (18.0, 150.0))?,
        thickness: number(params, "thickness", 5.0, (3.0, 15.0))?,
        angle: number(params, "angle", 90.0, (0.0, 180.0))?,
        print_layout: choice(params, "layout", "assembled", &["assembled", "print"])? == "print",
        bolt,
        hardware,
        clearance: number(params, "clearance", 0.3, (0.1, 1.0))?,
        hole_diameter: number(params, "hole_diameter", 4.5, (2.0, 12.0))?,
        holes_per_leg: integer(params, "holes_per_leg", 2, (1, 3))?,
        slot_travel: if slotted { slot_travel } else { 0.0 },
        // A sunk head would lock the screw in one place of the slot.
        countersink: boolean(params, "countersink", true)? && !slotted,
    };
    let l = layout(&r);

    if l.middle_lug < MIN_MIDDLE_LUG {
        let min = r.width + MIN_MIDDLE_LUG - l.middle_lug;
        return Err(field(
            "width",
            format!("must be at least {} mm for the {} bolt", up(min), r.bolt.to_uppercase()),
        ));
    }
    let head = head(&r);
    if r.holes_per_leg as f64 * (head + 2.0) > r.width {
        return Err(field("hole_diameter", "too large for bracket width and hole count"));
    }
    let min_leg = l.lug + l.rib + head + r.slot_travel + 2.0;
    for (key, leg) in [("leg_a", r.leg_a), ("leg_b", r.leg_b)] {
        if leg < min_leg {
            return Err(field(key, format!("must be at least {} mm", up(min_leg))));
        }
    }
    Ok(r)
}

/// One leg lying on Z = 0. `side` is 1 for a leg that points to +X and -1 for -X; `lugs` are the
/// start and width of its lugs along Y.
fn leg(r: &Request, l: &Layout, name: &str, axis_x: f64, side: f64, length: f64, lugs: &[(f64, f64)]) -> Vec<Step> {
    let (t, w) = (r.thickness, r.width);
    let end = length - l.lug;
    let start = axis_x + if side > 0.0 { l.plate } else { -end };
    let mut out = vec![box_step(true, Some(name), [start, 0.0, 0.0], [end - l.plate, w, t], None)];

    let outline = [[0.0, 0.0], [l.lug, 0.0], [l.lug, l.plate], [t, l.rib], [0.0, l.rib]]
        .map(|[z, x]: [f64; 2]| [z, side * x]);
    for &(y, width) in lugs {
        out.extend(prism_y([axis_x, y, 0.0], &outline, width, "join"));
        out.push(cylinder_step([axis_x, y, l.lug], 2.0 * l.lug, width, Some("Y"), "join"));
    }
    out.push(cylinder_step(
        [axis_x, -OVERRUN, l.lug],
        r.hardware.hole + r.clearance,
        w + 2.0 * OVERRUN,
        Some("Y"),
        "cut",
    ));

    let d = r.hole_diameter;
    let x = axis_x + side * (l.rib + end) / 2.0;
    for i in 0..r.holes_per_leg {
        let y = (i as f64 + 0.5) * w / r.holes_per_leg as f64;
        if r.slot_travel > 0.0 {
            out.extend(slot_steps([x - r.slot_travel / 2.0, y, 0.0], d, r.slot_travel, t, "Z"));
            continue;
        }
        out.push(cylinder_step([x, y, -OVERRUN], d, t + 2.0 * OVERRUN, None, "cut"));
        if r.countersink {
            let depth = (d / 2.0).min(t - 1.5);
            let (h, top) = (depth + 0.1, d + 2.0 * (depth + 0.1));
            out.push(cone_step([x, y, t - depth], d, top, h, None, "cut"));
        }
    }
    out
}

/// How far leg B turns up from lying flat, in degrees.
fn turn(r: &Request) -> f64 {
    if r.print_layout { 0.0 } else { round(180.0 - r.angle) }
}

/// Distance from the bolt axis of leg A to the leftmost point of the bracket.
fn left_extent(r: &Request, l: &Layout) -> f64 {
    let end = r.leg_b - l.lug;
    if r.print_layout {
        return 2.0 * l.lug + PRINT_SPACE + end;
    }
    let (sin, cos) = turn(r).to_radians().sin_cos();
    [(-end, -l.lug), (-end, r.thickness - l.lug), (-l.plate, -l.lug)]
        .into_iter()
        .map(|(x, z)| -(x * cos + z * sin))
        .fold(l.lug, f64::max)
}

/// The steps for leg A, then for leg B, and the `solid.move` that turns leg B to the angle
/// (without its body), if it has to turn. Each list creates its own body.
pub fn steps(r: &Request, origin_x: f64) -> ([Vec<Step>; 2], Option<Value>) {
    let l = layout(r);
    let axis_x = origin_x + left_extent(r, &l);
    let far = r.width - l.outer_lug;

    let mut a = leg(r, &l, LEG_A, axis_x, 1.0, r.leg_a, &[(0.0, l.outer_lug), (far, l.outer_lug)]);
    a.extend(prism_y(
        [axis_x, r.width - l.pocket.height, l.lug],
        &l.pocket.hexagon(),
        l.pocket.height + OVERRUN,
        "cut",
    ));

    let b_x = if r.print_layout { axis_x - 2.0 * l.lug - PRINT_SPACE } else { axis_x };
    let middle = [(l.outer_lug + r.clearance, l.middle_lug)];
    let b = leg(r, &l, LEG_B, b_x, -1.0, r.leg_b, &middle);
    let turned = (turn(r) > 0.0).then(|| {
        json!({
            "origin": [round(axis_x), 0.0, round(l.lug)],
            "axis": [0.0, 1.0, 0.0],
            "angle": format!("{} deg", turn(r)),
        })
    });
    ([a, b], turned)
}

pub fn reply(r: &Request, bodies: &[String; 2]) -> Value {
    let l = layout(r);
    let grip = r.width - l.pocket.height + r.hardware.nut_height + 1.0;
    json!({
        "bodies": bodies,
        "layout": if r.print_layout { "print" } else { "assembled" },
        "angle": r.angle,
        "bolt": r.bolt.to_uppercase(),
        "bolt_length": standard_bolt_length(round(grip)),
        "axis_height": round(l.lug),
        "notes": [
            "Print each leg flat on its mounting face; the print layout places them that way. No supports are needed in the nut pocket.",
            "Tighten the bolt to lock the angle by friction. For a hinge that keeps moving, use a lock nut and leave it slightly loose.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::Model;

    fn err(params: Value) -> &'static str {
        let PlanError::Field { field, .. } = request(&params).unwrap_err();
        field
    }

    #[test]
    fn default_bracket_turns_leg_b_up_by_90_degrees() {
        let r = request(&json!({})).unwrap();
        let ([a, b], turned) = steps(&r, 0.0);
        assert_eq!(a.iter().filter(|s| s.creates).count(), 1);
        assert_eq!(b.iter().filter(|s| s.creates).count(), 1);
        assert_eq!(turned.unwrap()["angle"], json!("90 deg"));
        // 40 - pocket 5 + nut 4.7 + 1 = 40.7, next stock length 45
        assert_eq!(reply(&r, &[LEG_A.into(), LEG_B.into()])["bolt_length"], json!(45.0));
        // at 90° the mounting face of leg B is one lug radius left of the axis
        let l = layout(&r);
        assert!((left_extent(&r, &l) - l.lug).abs() < 1e-9);
    }

    #[test]
    fn the_print_layout_and_a_flat_bracket_need_no_turn() {
        for p in [json!({"layout": "print"}), json!({"angle": 180.0})] {
            assert!(steps(&request(&p).unwrap(), 0.0).1.is_none(), "{p}");
        }
    }

    #[test]
    fn the_lugs_fill_the_width_with_the_clearance_between_them() {
        let l = layout(&request(&json!({"width": 60.0, "clearance": 0.4})).unwrap());
        assert!((2.0 * l.outer_lug + l.middle_lug + 0.8 - 60.0).abs() < 1e-9);
    }

    #[test]
    fn slots_let_the_screws_move_along_both_legs() {
        let r = request(&json!({"slotted": true, "slot_travel": 12.0, "layout": "print"})).unwrap();
        let l = layout(&r);
        let ([a, b], _) = steps(&r, 0.0);
        let axis_x = left_extent(&r, &l);
        let mid = (l.rib + r.leg_a - l.lug) / 2.0;
        for (leg, axis_x, side) in [(a, axis_x, 1.0), (b, axis_x - 2.0 * l.lug - PRINT_SPACE, -1.0)] {
            let m = Model::new(&leg);
            for y in [10.0, 30.0] {
                let gaps = m.gaps([axis_x + side * (mid - 14.0), y, 1.0], [side, 0.0, 0.0], 28.0);
                assert_eq!(gaps.len(), 1);
                // travel plus the hole diameter
                assert!((gaps[0].1 - gaps[0].0 - 16.5).abs() < 0.05, "{gaps:?}");
            }
        }
    }

    #[test]
    fn slots_need_longer_legs() {
        assert!(request(&json!({"leg_a": 30.0})).is_ok());
        assert_eq!(err(json!({"leg_a": 30.0, "slotted": true})), "leg_a");
        // the travel of round holes does not matter
        assert!(request(&json!({"leg_a": 30.0, "slot_travel": 50.0})).is_ok());
    }

    #[test]
    fn rejects_inconsistent_sizes_by_field() {
        assert_eq!(err(json!({"width": 18.0})), "width");
        assert_eq!(err(json!({"leg_a": 20.0})), "leg_a");
        assert_eq!(err(json!({"leg_b": 20.0})), "leg_b");
        assert_eq!(err(json!({"hole_diameter": 12.0})), "hole_diameter");
        assert_eq!(err(json!({"angle": 181.0})), "angle");
    }

    #[test]
    fn hostile_params_never_panic() {
        for params in [
            json!(null),
            json!([]),
            json!({"angle": "90"}),
            json!({"width": 1e308}),
            json!({"clearance": 0.0}),
            json!({"bolt": "M5"}),
            json!({"layout": "flat"}),
            json!({"holes_per_leg": 1.5}),
        ] {
            assert!(request(&params).is_err(), "{params}");
        }
    }
}
