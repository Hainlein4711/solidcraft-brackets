use serde_json::{Value, json};

use crate::common::{
    PlanError, Step, boolean, box_step, choice, cone_step, cylinder_step, field, number, round,
};

const OVERRUN: f64 = 1.0;
/// Least material left around the nut pocket, in X and in Z.
const POCKET_MARGIN: f64 = 2.0;
/// Hexagon nuts (across flats, height) and medium clearance hole for the bolt (metric & US).
const NUTS: [(&str, Nut); 4] = [
    ("m6", Nut { across_flats: 10.0, height: 5.2, hole: 6.6 }),
    ("m8", Nut { across_flats: 13.0, height: 6.8, hole: 9.0 }),
    ("1/4-20", Nut { across_flats: 11.11, height: 5.6, hole: 6.7 }),
    ("5/16-18", Nut { across_flats: 12.70, height: 6.8, hole: 8.4 }),
];
/// Stock bolt lengths (mm) the recommended length is rounded up to.
const BOLT_LENGTHS: [f64; 25] = [
    10.0, 12.0, 16.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0, 55.0, 60.0, 65.0, 70.0, 75.0,
    80.0, 90.0, 100.0, 110.0, 120.0, 130.0, 140.0, 150.0, 160.0, 180.0,
];

pub const BODY: &str = "Desk clamp";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nut {
    pub across_flats: f64,
    pub height: f64,
    pub hole: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub max_opening: f64,
    pub min_thickness: f64,
    pub jaw_depth: f64,
    pub width: f64,
    pub thickness: f64,
    pub bolt: String,
    pub nut: Nut,
    pub clearance: f64,
    pub mount: String,
    pub mount_size: f64,
    pub mount_hole: f64,
    pub countersink: bool,
}

/// The nut pocket and frame sizes that follow from a request.
struct Layout {
    pocket_flats: f64,
    pocket_corners: f64,
    pocket_height: f64,
    bolt_hole: f64,
    bottom_jaw: f64,
    height: f64,
    length: f64,
}

pub fn nut(bolt: &str) -> Option<Nut> {
    NUTS.iter().find(|(name, _)| *name == bolt).map(|(_, n)| *n)
}

pub fn standard_bolt_length(required: f64) -> f64 {
    BOLT_LENGTHS
        .iter()
        .copied()
        .find(|&l| l >= required - 1e-9)
        .unwrap_or_else(|| (required / 10.0).ceil() * 10.0)
}

fn pocket_flats(nut: &Nut, clearance: f64) -> f64 {
    round(nut.across_flats + 2.0 * clearance)
}

fn pocket_corners(nut: &Nut, clearance: f64) -> f64 {
    round(pocket_flats(nut, clearance) * 2.0 / 3.0_f64.sqrt())
}

fn layout(r: &Request) -> Layout {
    let pocket_height = round(r.nut.height + 2.0 * r.clearance);
    let bottom_jaw = round(pocket_height + 2.0 * r.thickness);
    Layout {
        pocket_flats: pocket_flats(&r.nut, r.clearance),
        pocket_corners: pocket_corners(&r.nut, r.clearance),
        pocket_height,
        bolt_hole: round(r.nut.hole + r.clearance),
        bottom_jaw,
        height: round(bottom_jaw + r.max_opening + r.thickness),
        length: round(r.thickness + r.jaw_depth),
    }
}

/// Rounds a lower limit up to 0.1 mm for messages.
fn up(v: f64) -> f64 {
    (v * 10.0 - 1e-9).ceil() / 10.0
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let max_opening = number(params, "max_opening", 40.0, (10.0, 100.0))?;
    let min_thickness = number(params, "min_thickness", 15.0, (3.0, 95.0))?;
    let jaw_depth = number(params, "jaw_depth", 40.0, (20.0, 120.0))?;
    let width = number(params, "width", 30.0, (15.0, 100.0))?;
    let thickness = number(params, "thickness", 6.0, (3.0, 15.0))?;
    let bolt = choice(params, "bolt", "m8", &["m6", "m8", "1/4-20", "5/16-18"])?;
    let clearance = number(params, "clearance", 0.3, (0.0, 1.0))?;
    let mount = choice(params, "mount", "plate", &["none", "plate", "boss"])?;
    let mount_size = number(params, "mount_size", 30.0, (5.0, 80.0))?;
    let mount_hole = number(params, "mount_hole", 5.0, (2.0, 12.0))?;
    let countersink = boolean(params, "countersink", true)?;
    let nut = nut(&bolt).ok_or_else(|| field("bolt", "must be one of: m6, m8, 1/4-20, 5/16-18"))?;
    let size = bolt.to_uppercase();

    if min_thickness >= max_opening {
        return Err(field("min_thickness", "must be less than max_opening"));
    }
    let min_width = pocket_corners(&nut, clearance) + 2.0 * POCKET_MARGIN;
    if width < min_width {
        return Err(field(
            "width",
            format!("must be at least {} mm for the {size} nut pocket", up(min_width)),
        ));
    }
    let min_jaw = pocket_flats(&nut, clearance) + 2.0 * (POCKET_MARGIN + 1.0);
    if jaw_depth < min_jaw {
        return Err(field(
            "jaw_depth",
            format!("must be at least {} mm for the {size} nut pocket", up(min_jaw)),
        ));
    }
    if mount == "plate" {
        if 2.0 * mount_hole + 4.0 > width {
            return Err(field("mount_hole", "too large for two holes across the clamp width"));
        }
        if mount_size < mount_hole + 6.0 {
            return Err(field("mount_size", "plate too short for the mounting hole diameter"));
        }
    }
    if mount == "boss" && mount_hole > width - 6.0 {
        return Err(field("mount_hole", "must leave a 3 mm wall in the boss"));
    }

    Ok(Request {
        max_opening,
        min_thickness,
        jaw_depth,
        width,
        thickness,
        bolt,
        nut,
        clearance,
        mount,
        mount_size,
        mount_hole,
        countersink,
    })
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let t = r.thickness;
    let w = r.width;
    let l = layout(r);
    let plate = r.mount == "plate";
    // The mounting plate reaches back from the spine, so the frame starts after it.
    let fx = if plate { round(origin_x + r.mount_size) } else { origin_x };
    let bolt_x = round(fx + t + r.jaw_depth / 2.0);
    let cz = round(w / 2.0);

    let mut out = vec![
        // C-frame: one block, X = spine side to jaw tips, Y = up, Z = clamp width
        box_step(true, Some(BODY), [fx, 0.0, 0.0], [l.length, l.height, w], None),
        // Opening for the board between the jaws
        box_step(
            false,
            None,
            [round(fx + t), l.bottom_jaw, -OVERRUN],
            [round(r.jaw_depth + OVERRUN), r.max_opening, round(w + 2.0 * OVERRUN)],
            Some("cut"),
        ),
    ];

    // Captive nut pocket in the bottom jaw: the lower half of the hexagon (flats square to X)
    // and a slot of the same width out through the Z = width side, so the nut slides in from
    // the side and the pocket prints without overhangs when the clamp lies on Z = 0.
    let half_flats = round(l.pocket_flats / 2.0);
    let half_corners = round(l.pocket_corners / 2.0);
    let quarter_corners = round(l.pocket_corners / 4.0);
    let slot_end = round(w - cz + OVERRUN);
    out.push(Step {
        command: "sketch.create",
        params: json!({
            "plane": {
                "origin": [bolt_x, t, cz],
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
            "points": [
                [-half_corners, 0.0],
                [-quarter_corners, -half_flats],
                [slot_end, -half_flats],
                [slot_end, half_flats],
                [-quarter_corners, half_flats],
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
            "sketch": null,
            "distance": l.pocket_height,
            "operation": "cut"
        }),
        creates: false,
        uses_sketch: true,
    });

    // Vertical bolt path through the bottom jaw and the nut pocket
    out.push(cylinder_step(
        [bolt_x, -OVERRUN, cz],
        l.bolt_hole,
        round(l.bottom_jaw + 2.0 * OVERRUN),
        Some("Y"),
        "cut",
    ));

    let top = l.height;
    match r.mount.as_str() {
        "plate" => {
            // Flat plate level with the top jaw, reaching back past the spine
            out.push(box_step(
                false,
                None,
                [origin_x, round(top - t), 0.0],
                [round(r.mount_size + t), t, w],
                Some("join"),
            ));
            let hx = round(origin_x + r.mount_size / 2.0);
            let csk_d = round(r.mount_hole + 3.6);
            let csk_h = round((t * 0.45).clamp(1.2, 3.0));
            for hz in [round(w * 0.28), round(w * 0.72)] {
                out.push(cylinder_step(
                    [hx, round(top - t - OVERRUN), hz],
                    r.mount_hole,
                    round(t + 2.0 * OVERRUN),
                    Some("Y"),
                    "cut",
                ));
                // Countersunk from below, so the plate's top stays flat for the mounted part
                if r.countersink {
                    out.push(cone_step(
                        [hx, round(top - t - 0.1), hz],
                        csk_d,
                        r.mount_hole,
                        round(csk_h + 0.1),
                        Some("Y"),
                        "cut",
                    ));
                }
            }
        }
        "boss" => {
            // Round boss as wide as the clamp, so it rests on the build plate when printed
            let bx = round(fx + (l.length / 2.0).max(w / 2.0));
            out.push(cylinder_step([bx, top, cz], w, r.mount_size, Some("Y"), "join"));
            out.push(cylinder_step(
                [bx, top, cz],
                r.mount_hole,
                round(r.mount_size + OVERRUN),
                Some("Y"),
                "cut",
            ));
        }
        _ => {}
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    let l = layout(r);
    let required = l.bottom_jaw + r.max_opening - r.min_thickness;
    json!({
        "body": body,
        "bolt": r.bolt.to_uppercase(),
        "max_opening": r.max_opening,
        "bolt_length": standard_bolt_length(round(required)),
        "nut_pocket": {
            "across_flats": l.pocket_flats,
            "height": l.pocket_height,
        },
        "notes": [
            "Print on its side (flat on Z = 0 as oriented) so the jaws and the spine are laid down along their layers; the nut slides into its pocket from that side.",
            "The bolt length takes a board down to min_thickness; put a pad on the bolt tip so it does not mark the board.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field_of(e: PlanError) -> &'static str {
        match e {
            PlanError::Field { field, .. } => field,
        }
    }

    fn numbers(v: &Value, out: &mut Vec<f64>) {
        match v {
            Value::Number(n) => out.extend(n.as_f64()),
            Value::Array(a) => a.iter().for_each(|x| numbers(x, out)),
            Value::Object(o) => o.values().for_each(|x| numbers(x, out)),
            _ => {}
        }
    }

    #[test]
    fn nut_table_has_m6_and_m8() {
        let m6 = nut("m6").unwrap();
        assert_eq!((m6.across_flats, m6.height, m6.hole), (10.0, 5.2, 6.6));
        let m8 = nut("m8").unwrap();
        assert_eq!((m8.across_flats, m8.height, m8.hole), (13.0, 6.8, 9.0));
        assert!(nut("m10").is_none());
    }

    #[test]
    fn bolt_length_rounds_up_to_a_stock_length() {
        assert_eq!(standard_bolt_length(44.4), 45.0);
        assert_eq!(standard_bolt_length(45.0), 45.0);
        assert_eq!(standard_bolt_length(135.8), 140.0);
        assert_eq!(standard_bolt_length(213.0), 220.0);
    }

    #[test]
    fn builds_default_desk_clamp() {
        let r = request(&json!({})).unwrap();
        assert_eq!(r.bolt, "m8");
        assert_eq!(r.mount, "plate");
        let s = steps(&r, 0.0);
        assert!(s[0].creates);
        assert_eq!(s[0].params["body_name"], json!(BODY));
        // frame, opening, nut pocket (4), bolt hole, plate, 2 holes + 2 countersinks
        assert_eq!(s.len(), 12);
        let out = reply(&r, BODY);
        assert_eq!(out["bolt"], json!("M8"));
        assert_eq!(out["bolt_length"], json!(45.0));
        assert_eq!(out["nut_pocket"]["across_flats"], json!(13.6));
    }

    #[test]
    fn nut_pocket_opens_through_the_side_and_is_cut() {
        let r = request(&json!({"bolt": "m6", "clearance": 0.2, "width": 24.0})).unwrap();
        let s = steps(&r, 0.0);
        let line = s.iter().find(|st| st.command == "sketch.line").unwrap();
        let pts = line.params["points"].as_array().unwrap();
        let max_u = pts.iter().filter_map(|p| p[0].as_f64()).fold(f64::MIN, f64::max);
        let max_v = pts.iter().filter_map(|p| p[1].as_f64()).fold(f64::MIN, f64::max);
        // the slot runs past the clamp's side face (Z = width, half the width from the bolt axis)
        assert!(max_u > 12.0);
        // flats 10 + 2 x 0.2 apart
        assert!((max_v - 5.2).abs() < 1e-9);
        let extrude = s.iter().find(|st| st.command == "solid.extrude").unwrap();
        assert_eq!(extrude.params["operation"], json!("cut"));
        assert!((extrude.params["distance"].as_f64().unwrap() - 5.6).abs() < 1e-9);
    }

    #[test]
    fn mounts_change_the_steps() {
        let none = steps(&request(&json!({"mount": "none"})).unwrap(), 0.0);
        assert_eq!(none.len(), 7);
        let boss = steps(&request(&json!({"mount": "boss", "width": 32.0})).unwrap(), 0.0);
        assert_eq!(boss.len(), 9);
        let post = &boss[7];
        assert_eq!(post.params["operation"], json!("join"));
        assert_eq!(post.params["diameter"], json!(32.0));
        let plain = steps(&request(&json!({"countersink": false})).unwrap(), 0.0);
        assert_eq!(plain.len(), 10);
    }

    #[test]
    fn rejects_inconsistent_sizes_by_field() {
        let cases = [
            (json!({"min_thickness": 40.0, "max_opening": 30.0}), "min_thickness"),
            (json!({"width": 15.0, "bolt": "m8"}), "width"),
            (json!({"jaw_depth": 20.0, "bolt": "m8", "clearance": 1.0}), "jaw_depth"),
            (json!({"mount": "plate", "mount_size": 8.0, "mount_hole": 5.0}), "mount_size"),
            (json!({"mount": "plate", "width": 20.0, "mount_hole": 9.0}), "mount_hole"),
            (json!({"mount": "boss", "width": 17.0, "bolt": "m6", "mount_hole": 12.0}), "mount_hole"),
        ];
        for (params, expected) in cases {
            assert_eq!(field_of(request(&params).unwrap_err()), expected, "{params}");
        }
        // the plate's limits do not apply without a plate
        assert!(request(&json!({"mount": "none", "mount_size": 5.0, "mount_hole": 12.0})).is_ok());
    }

    #[test]
    fn hostile_params_never_panic() {
        let hostile = [
            json!(null),
            json!([]),
            json!("desk"),
            json!(42),
            json!({"max_opening": "40"}),
            json!({"max_opening": -1.0}),
            json!({"max_opening": 1e308}),
            json!({"width": true}),
            json!({"thickness": 0.0}),
            json!({"bolt": "M8"}),
            json!({"bolt": 8}),
            json!({"mount": "hook"}),
            json!({"clearance": -0.1}),
            json!({"countersink": "yes"}),
            json!({"mount_hole": []}),
        ];
        for params in hostile {
            assert!(request(&params).is_err(), "{params}");
        }
    }

    #[test]
    fn every_valid_extreme_gives_finite_positive_sizes() {
        for bolt in ["m6", "m8"] {
            for mount in ["none", "plate", "boss"] {
                for (opening, min_t) in [(10.0, 3.0), (100.0, 95.0)] {
                    for (jaw, width, t, c) in [(22.0, 22.0, 3.0, 0.0), (120.0, 100.0, 15.0, 1.0)] {
                        let params = json!({
                            "bolt": bolt, "mount": mount, "max_opening": opening,
                            "min_thickness": min_t, "jaw_depth": jaw, "width": width,
                            "thickness": t, "clearance": c, "mount_size": 20.0, "mount_hole": 4.0,
                        });
                        let r = request(&params).unwrap();
                        for st in steps(&r, 12.5) {
                            let mut nums = Vec::new();
                            numbers(&st.params, &mut nums);
                            assert!(nums.iter().all(|n| n.is_finite()), "{params}");
                            for key in ["length", "width", "height", "diameter", "distance"] {
                                if let Some(n) = st.params.get(key).and_then(Value::as_f64) {
                                    assert!(n > 0.0, "{key} in {params}");
                                }
                            }
                        }
                        let out = reply(&r, BODY);
                        assert!(out["bolt_length"].as_f64().unwrap() >= 10.0);
                    }
                }
            }
        }
    }
}
