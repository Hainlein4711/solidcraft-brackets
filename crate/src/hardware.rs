//! Metric bolt and nut sizes and the nut pockets shared by the bolted tools.

use serde_json::json;

use crate::common::{Step, round};

pub const OVERRUN: f64 = 1.0;
/// Least material left around a nut pocket.
pub const POCKET_MARGIN: f64 = 2.0;
pub const BOLTS: [&str; 9] = [
    "m3", "m4", "m5", "m6", "m8", "#6-32", "#8-32", "#10-24", "1/4-20",
];

/// ISO metric hexagon nut (across flats, height), medium clearance hole and washer diameter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hardware {
    pub across_flats: f64,
    pub nut_height: f64,
    pub hole: f64,
    pub washer: f64,
}

pub fn hardware(bolt: &str) -> Option<Hardware> {
    let (across_flats, nut_height, hole, washer) = match bolt {
        "m3" => (5.5, 2.4, 3.4, 7.0),
        "m4" => (7.0, 3.2, 4.5, 9.0),
        "m5" => (8.0, 4.7, 5.5, 10.0),
        "m6" => (10.0, 5.2, 6.6, 12.0),
        "m8" => (13.0, 6.8, 9.0, 16.0),
        "#6-32" => (7.94, 2.8, 3.8, 9.5),
        "#8-32" => (8.73, 3.2, 4.5, 11.1),
        "#10-24" => (9.53, 3.3, 5.1, 12.7),
        "1/4-20" => (11.11, 5.6, 6.7, 15.9),
        _ => return None,
    };
    Some(Hardware { across_flats, nut_height, hole, washer })
}

/// Rounds a lower limit up to 0.1 mm for messages.
pub fn up(v: f64) -> f64 {
    (v * 10.0 - 1e-9).ceil() / 10.0
}

/// A hexagonal nut pocket: the nut plus the fit clearance on each side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pocket {
    pub flats: f64,
    pub corners: f64,
    pub height: f64,
}

pub fn pocket(h: &Hardware, clearance: f64) -> Pocket {
    let flats = round(h.across_flats + 2.0 * clearance);
    Pocket {
        flats,
        corners: round(flats * 2.0 / 3.0_f64.sqrt()),
        height: round(h.nut_height + clearance),
    }
}

impl Pocket {
    /// Hexagon with two corners on the Z axis, as `[z, x]` points around the bolt axis. Printed
    /// with Z up, its roof is a 60° point and needs no support.
    pub fn hexagon(&self) -> Vec<[f64; 2]> {
        let (f, c, q) = (self.flats / 2.0, self.corners / 2.0, self.corners / 4.0);
        vec![[-c, 0.0], [-q, -f], [q, -f], [c, 0.0], [q, f], [-q, f]]
    }

    /// The lower half of the hexagon and a slot of the same width up to `z = slot_end`, so the
    /// nut slides in from above.
    pub fn slot(&self, slot_end: f64) -> Vec<[f64; 2]> {
        let (f, c, q) = (self.flats / 2.0, self.corners / 2.0, self.corners / 4.0);
        vec![[-c, 0.0], [-q, -f], [slot_end, -f], [slot_end, f], [-q, f]]
    }
}

/// Extrudes a closed outline of `[z, x]` points, relative to `origin`, along +Y into the body
/// being built.
pub fn prism_y(origin: [f64; 3], points: &[[f64; 2]], distance: f64, op: &str) -> Vec<Step> {
    let step = |command, params, uses_sketch| Step { command, params, creates: false, uses_sketch };
    let points: Vec<[f64; 2]> = points.iter().map(|p| p.map(round)).collect();
    vec![
        step(
            "sketch.create",
            json!({ "plane": {
                "origin": origin.map(round),
                "x_dir": [0.0, 0.0, 1.0],
                "y_dir": [1.0, 0.0, 0.0],
            }}),
            false,
        ),
        step("sketch.line", json!({ "points": points, "closed": true }), true),
        step("sketch.finish", json!({}), false),
        step(
            "solid.extrude",
            json!({ "sketch": null, "distance": round(distance), "operation": op }),
            true,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_offered_bolt_has_sizes_that_fit_together() {
        for bolt in BOLTS {
            let h = hardware(bolt).unwrap();
            assert!(h.hole < h.across_flats && h.across_flats < h.washer, "{bolt}");
        }
        assert!(hardware("m10").is_none());
    }

    #[test]
    fn pocket_adds_the_clearance_on_each_side() {
        let p = pocket(&hardware("m5").unwrap(), 0.3);
        assert_eq!((p.flats, p.height), (8.6, 5.0));
        assert!((p.corners - 9.930424).abs() < 1e-6);
    }
}
