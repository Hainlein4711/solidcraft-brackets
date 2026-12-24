//! Closing pipe clamp: a base and a cap bolted together around the pipe.
//!
//! The pipe runs along Z, so both halves print flat on Z = 0 with their layers along the ring.
//! X runs across the clamp and Y away from the wall, which is at Y = 0. The halves stay `gap`
//! apart around the pipe, so the bolts clamp the pipe before the halves meet. The nuts slide into
//! the base from the Z = width side.

use serde_json::{Value, json};

use crate::common::{
    PlanError, Step, boolean, box_step, choice, cone_step, cylinder_step, field, number, round,
};
use crate::desk_clamp::standard_bolt_length;
use crate::hardware::{
    BOLTS, Hardware, OVERRUN, POCKET_MARGIN, Pocket, hardware, pocket, prism_y, up,
};

pub const BASE: &str = "Pipe clamp base";
pub const CAP: &str = "Pipe clamp cap";
/// Least material behind the nut and under a sunk screw head.
const FLOOR: f64 = 2.0;
/// How far a screw head under the pipe is sunk below the bore, so it never touches the pipe.
const HEAD_CLEARANCE: f64 = 0.3;

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub pipe_diameter: f64,
    pub liner: f64,
    pub width: f64,
    pub thickness: f64,
    pub gap: f64,
    pub bolt: String,
    pub hardware: Hardware,
    pub clearance: f64,
    pub mount: String,
    pub standoff: f64,
    pub flange_length: f64,
    pub mount_hole: f64,
    pub countersink: bool,
}

/// Sizes that follow from a request.
struct Layout {
    pocket: Pocket,
    bore: f64,
    outer: f64,
    /// Bolt axis, from the pipe axis.
    bolt_x: f64,
    /// Half the width of the clamp without its flanges.
    half: f64,
    /// Top of the base.
    split: f64,
    /// Pipe axis above Y = 0.
    axis_y: f64,
    bolt_length: f64,
}

fn layout(r: &Request) -> Layout {
    let pocket = pocket(&r.hardware, r.clearance);
    let bore = r.pipe_diameter / 2.0 + r.liner;
    let outer = bore + r.thickness;
    let bolt_x = outer + r.hardware.washer / 2.0;
    let mut split = if r.mount == "none" {
        r.thickness + pocket.height + FLOOR
    } else {
        r.standoff + bore - r.gap / 2.0
    };
    // Without a mount the ears could end level with the back of the ring; keep the two faces apart.
    if r.mount == "none" && (split - (outer - r.gap / 2.0)).abs() < 0.2 {
        split += 0.4;
    }
    Layout {
        pocket,
        bore,
        outer,
        bolt_x,
        half: bolt_x + (r.hardware.washer / 2.0).max(pocket.flats / 2.0 + POCKET_MARGIN),
        split,
        axis_y: split + r.gap / 2.0,
        bolt_length: standard_bolt_length(round(2.0 * r.thickness + r.gap + pocket.height + 1.0)),
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let bolt = choice(params, "bolt", "m5", &BOLTS)?;
    let hardware = hardware(&bolt).ok_or_else(|| field("bolt", "unknown size"))?;
    let r = Request {
        pipe_diameter: number(params, "pipe_diameter", 25.0, (6.0, 160.0))?,
        liner: number(params, "liner", 0.0, (0.0, 5.0))?,
        width: number(params, "width", 20.0, (10.0, 80.0))?,
        thickness: number(params, "thickness", 5.0, (3.0, 15.0))?,
        gap: number(params, "gap", 2.0, (0.5, 4.0))?,
        bolt,
        hardware,
        clearance: number(params, "clearance", 0.3, (0.0, 1.0))?,
        mount: choice(params, "mount", "flange", &["flange", "center", "none"])?,
        standoff: number(params, "standoff", 8.0, (3.0, 100.0))?,
        flange_length: number(params, "flange_length", 18.0, (10.0, 60.0))?,
        mount_hole: number(params, "mount_hole", 4.5, (2.5, 12.0))?,
        countersink: boolean(params, "countersink", true)?,
    };
    let l = layout(&r);

    let min_width = (l.pocket.corners + 2.0 * POCKET_MARGIN).max(r.hardware.washer);
    if r.width < min_width {
        return Err(field(
            "width",
            format!(
                "must be at least {} mm for the {} nut pocket",
                up(min_width),
                r.bolt.to_uppercase()
            ),
        ));
    }
    if r.mount == "none" {
        return Ok(r);
    }

    // The nut needs a floor behind it, and the bolt must not reach the wall with the gap closed.
    let min_split = (r.thickness + l.pocket.height + FLOOR).max(l.bolt_length - r.thickness + 0.5);
    let min_standoff = min_split - (l.split - r.standoff);
    if r.standoff < min_standoff - 1e-9 {
        return Err(field(
            "standoff",
            format!("must be at least {} mm for the bolts and nuts", up(min_standoff)),
        ));
    }
    let head = 2.0 * r.mount_hole;
    if r.mount == "center" {
        if head > 1.8 * l.bore || head + 2.0 > r.width {
            return Err(field("mount_hole", "screw head does not fit inside the clamp"));
        }
        let min = r.mount_hole / 2.0 + HEAD_CLEARANCE + FLOOR;
        if r.standoff < min {
            return Err(field(
                "standoff",
                format!("must be at least {} mm to sink the screw head", up(min)),
            ));
        }
    } else if head + 2.0 > r.flange_length.min(r.width) {
        return Err(field("mount_hole", "screw head does not fit on the flange"));
    }
    Ok(r)
}

fn flange(r: &Request) -> f64 {
    if r.mount == "flange" { r.flange_length } else { 0.0 }
}

/// The steps for the base, then for the cap. Each list creates its own body.
pub fn steps(r: &Request, origin_x: f64) -> [Vec<Step>; 2] {
    let l = layout(r);
    let (t, w) = (r.thickness, r.width);
    let cx = origin_x + flange(r) + l.half;
    let cz = w / 2.0;
    let through = w + 2.0 * OVERRUN;
    let bore = || cylinder_step([cx, l.axis_y, -OVERRUN], 2.0 * l.bore, through, None, "cut");
    let ring = |name: &str| {
        let mut s = cylinder_step([cx, l.axis_y, 0.0], 2.0 * l.outer, w, None, "new");
        s.params["body_name"] = json!(name);
        s.creates = true;
        s
    };
    // Removes the half of the ring that belongs to the other part.
    let halve = |y: f64| {
        let size = [2.0 * (l.outer + OVERRUN), l.outer + r.gap + OVERRUN, through];
        box_step(false, None, [cx - l.outer - OVERRUN, y, -OVERRUN], size, Some("cut"))
    };
    let bolts = [cx - l.bolt_x, cx + l.bolt_x];
    let bolt_hole = r.hardware.hole + r.clearance;

    let mut base = Vec::new();
    let block = [2.0 * l.half, l.split, w];
    if r.mount == "none" {
        base.push(ring(BASE));
        base.push(halve(l.split));
        base.push(box_step(false, None, [cx - l.half, 0.0, 0.0], block, Some("join")));
    } else {
        base.push(box_step(true, Some(BASE), [cx - l.half, 0.0, 0.0], block, None));
        if r.mount == "flange" {
            let size = [2.0 * (l.half + r.flange_length), t, w];
            base.push(box_step(false, None, [origin_x, 0.0, 0.0], size, Some("join")));
        }
    }
    base.push(bore());
    for x in bolts {
        let seat = [x, l.split - t - l.pocket.height, cz];
        base.extend(prism_y(seat, &l.pocket.slot(w - cz + OVERRUN), l.pocket.height, "cut"));
        let length = l.split + 2.0 * OVERRUN;
        base.push(cylinder_step([x, -OVERRUN, cz], bolt_hole, length, Some("Y"), "cut"));
    }
    let d = r.mount_hole;
    if r.mount == "flange" {
        for x in [origin_x + r.flange_length / 2.0, 2.0 * cx - origin_x - r.flange_length / 2.0] {
            let length = t + 2.0 * OVERRUN;
            base.push(cylinder_step([x, -OVERRUN, cz], d, length, Some("Y"), "cut"));
            if r.countersink {
                let depth = (d / 2.0).min(t - 1.5);
                let (h, top) = (depth + 0.1, d + 2.0 * (depth + 0.1));
                base.push(cone_step([x, t - depth, cz], d, top, h, Some("Y"), "cut"));
            }
        }
    } else if r.mount == "center" {
        // One screw through the middle, its head sunk below the pipe.
        let s = r.standoff - HEAD_CLEARANCE;
        base.push(cylinder_step([cx, -OVERRUN, cz], d, s + OVERRUN, Some("Y"), "cut"));
        base.push(cone_step([cx, s - d / 2.0, cz], d, 2.0 * d, d / 2.0, Some("Y"), "cut"));
        base.push(cylinder_step([cx, s, cz], 2.0 * d, l.bore, Some("Y"), "cut"));
    }

    let bottom = l.split + r.gap;
    let mut cap = vec![
        ring(CAP),
        halve(bottom - l.outer - r.gap - OVERRUN),
        box_step(false, None, [cx - l.half, bottom, 0.0], [2.0 * l.half, t, w], Some("join")),
        bore(),
    ];
    for x in bolts {
        let from = [x, bottom - OVERRUN, cz];
        cap.push(cylinder_step(from, bolt_hole, t + 2.0 * OVERRUN, Some("Y"), "cut"));
    }
    [base, cap]
}

pub fn reply(r: &Request, bodies: &[String; 2]) -> Value {
    let l = layout(r);
    json!({
        "bodies": bodies,
        "mount": r.mount,
        "bore_diameter": round(2.0 * l.bore),
        "overall_width": round(2.0 * (l.half + flange(r))),
        "bolt": r.bolt.to_uppercase(),
        "bolt_count": 2,
        "bolt_length": l.bolt_length,
        "notes": [
            "Print both halves flat on Z = 0 as oriented, so the layers run around the ring; the nuts slide into the base from the top without supports.",
            "The halves stay apart by the gap when the clamp grips; if they touch, the pipe is too thin or needs a liner.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn err(params: Value) -> &'static str {
        let PlanError::Field { field, .. } = request(&params).unwrap_err();
        field
    }

    #[test]
    fn default_clamp_is_two_bodies_with_an_m5x20() {
        let r = request(&json!({})).unwrap();
        let [base, cap] = steps(&r, 0.0);
        assert_eq!(base.iter().filter(|s| s.creates).count(), 1);
        assert_eq!(cap.iter().filter(|s| s.creates).count(), 1);
        let out = reply(&r, &[BASE.into(), CAP.into()]);
        // 5 + 5 + gap 2 + pocket 5 + 1 = 18, next stock length 20
        assert_eq!(out["bolt_length"], json!(20.0));
        assert_eq!(out["bore_diameter"], json!(25.0));
        // 2 x (12.5 + 5 + washer 5 + half flats 4.3 + 2 + flange 18)
        assert_eq!(out["overall_width"], json!(93.6));
    }

    #[test]
    fn the_liner_widens_the_bore_and_not_the_wall() {
        let r = request(&json!({"liner": 1.5})).unwrap();
        let l = layout(&r);
        assert_eq!((l.bore, l.outer), (14.0, 19.0));
    }

    #[test]
    fn bolts_never_reach_the_wall() {
        for bolt in BOLTS {
            for d in [6.0, 25.0, 160.0] {
                for t in [3.0, 5.0, 15.0] {
                    let p = json!({"bolt": bolt, "pipe_diameter": d, "thickness": t,
                        "width": 30.0, "standoff": 40.0});
                    let l = layout(&request(&p).unwrap());
                    assert!(l.split + t - l.bolt_length >= 0.5 - 1e-9, "{p}");
                }
            }
        }
    }

    #[test]
    fn rejects_inconsistent_sizes_by_field() {
        assert_eq!(err(json!({"bolt": "m8", "width": 15.0})), "width");
        assert_eq!(err(json!({"pipe_diameter": 8.0, "standoff": 3.0})), "standoff");
        assert_eq!(err(json!({"mount_hole": 12.0})), "mount_hole");
        assert_eq!(err(json!({"mount": "center", "pipe_diameter": 8.0, "standoff": 30.0})), "mount_hole");
        assert_eq!(
            err(json!({"mount": "center", "pipe_diameter": 60.0, "standoff": 3.0, "mount_hole": 5.0})),
            "standoff"
        );
        // without a mount its sizes do not matter
        assert!(request(&json!({"mount": "none", "standoff": 3.0, "mount_hole": 12.0})).is_ok());
    }

    #[test]
    fn hostile_params_never_panic() {
        for params in [
            json!(null),
            json!([]),
            json!({"pipe_diameter": "25"}),
            json!({"pipe_diameter": 1e308}),
            json!({"gap": 0.0}),
            json!({"bolt": "m10"}),
            json!({"mount": 3}),
            json!({"countersink": "yes"}),
        ] {
            assert!(request(&params).is_err(), "{params}");
        }
    }
}
