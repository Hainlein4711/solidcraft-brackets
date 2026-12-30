//! Double pipe clamp: joins two pipes side by side or crossed at 90°.
//!
//! Parallel: both pipes run along Z between one base and one cap, with a bolt on each side of
//! each pipe. Crossed: four square halves stacked along Y, pipe 1 along Z and pipe 2 along X, held
//! by four bolts through the whole stack. The part between the pipes is split, so every half
//! prints with its pipe upright and needs no supports. The halves around a pipe stay `gap` apart,
//! so the bolts clamp the pipes before the halves meet.

use serde_json::{Value, json};

use crate::common::{
    PlanError, Step, box_step, choice, cylinder_step, field, number, round,
};
use crate::desk_clamp::standard_bolt_length;
use crate::hardware::{
    BOLTS, Hardware, OVERRUN, POCKET_MARGIN, Pocket, hardware, pocket, prism_y, up,
};

pub const PARALLEL: [&str; 2] = ["Double clamp base", "Double clamp cap"];
pub const CROSSED: [&str; 4] = [
    "Cross clamp pipe 1 outer half",
    "Cross clamp pipe 1 inner half",
    "Cross clamp pipe 2 inner half",
    "Cross clamp pipe 2 outer half",
];
/// Least material behind a nut, and between a bore and a bolt.
const FLOOR: f64 = 2.0;
/// Space between the halves in the print layout.
const PRINT_SPACE: f64 = 5.0;
/// The longest bolt a crossed clamp may ask for.
const LONGEST_BOLT: f64 = 180.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub crossed: bool,
    pub pipes: [f64; 2],
    pub liner: f64,
    pub gap: f64,
    /// Distance between the pipe axes of a parallel clamp.
    pub spacing: f64,
    pub width: f64,
    pub thickness: f64,
    pub bolt: String,
    pub hardware: Hardware,
    pub clearance: f64,
    pub print_layout: bool,
}

impl Request {
    fn bore(&self, pipe: usize) -> f64 {
        self.pipes[pipe] / 2.0 + self.liner
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let bolt = choice(params, "bolt", "m5", &BOLTS)?;
    let hardware = hardware(&bolt).ok_or_else(|| field("bolt", "unknown size"))?;
    let arrangement = choice(params, "arrangement", "parallel", &["parallel", "crossed"])?;
    let mut r = Request {
        crossed: arrangement == "crossed",
        pipes: [
            number(params, "pipe_diameter_1", 25.0, (6.0, 100.0))?,
            number(params, "pipe_diameter_2", 25.0, (6.0, 100.0))?,
        ],
        liner: number(params, "liner", 0.0, (0.0, 5.0))?,
        gap: number(params, "gap", 2.0, (0.5, 4.0))?,
        spacing: number(params, "spacing", 0.0, (0.0, 300.0))?,
        width: number(params, "width", 20.0, (10.0, 80.0))?,
        thickness: number(params, "thickness", 5.0, (3.0, 15.0))?,
        bolt,
        hardware,
        clearance: number(params, "clearance", 0.3, (0.0, 1.0))?,
        print_layout: choice(params, "layout", "assembled", &["assembled", "print"])? == "print",
    };

    if r.crossed {
        if stack(&r).bolt_length > LONGEST_BOLT {
            return Err(field(
                "pipe_diameter_1",
                format!("the crossed pipes need bolts longer than {LONGEST_BOLT} mm; use thinner pipes or walls"),
            ));
        }
        return Ok(r);
    }
    let pocket = pocket(&r.hardware, r.clearance);
    let min_width = (pocket.corners + 2.0 * POCKET_MARGIN).max(r.hardware.washer);
    if r.width < min_width {
        return Err(field(
            "width",
            format!("must be at least {} mm for the {} nut pocket", up(min_width), r.bolt.to_uppercase()),
        ));
    }
    let min_spacing = r.bore(0) + r.bore(1) + 2.0 * r.thickness + r.hardware.washer;
    if r.spacing == 0.0 {
        r.spacing = round(min_spacing);
    } else if r.spacing < min_spacing - 1e-9 {
        return Err(field(
            "spacing",
            format!("must be 0 or at least {} mm for the bolt between the pipes", up(min_spacing)),
        ));
    }
    Ok(r)
}

/// Sizes of a parallel clamp, X from its left edge.
struct Pair {
    pocket: Pocket,
    pipes: [f64; 2],
    bolts: [f64; 3],
    length: f64,
    /// Top of the base.
    split: f64,
    bolt_length: f64,
}

fn pair(r: &Request) -> Pair {
    let pocket = pocket(&r.hardware, r.clearance);
    let outer = [r.bore(0) + r.thickness, r.bore(1) + r.thickness];
    let washer = r.hardware.washer / 2.0;
    let edge = washer.max(pocket.flats / 2.0 + POCKET_MARGIN);
    let first = edge + washer + outer[0];
    let second = first + r.spacing;
    let last = second + outer[1] + washer;
    let mut split = r.thickness + pocket.height + FLOOR;
    // Keep the back of the ears off the backs of the rings; level faces would merge badly.
    while outer.iter().any(|o| (split - (o - r.gap / 2.0)).abs() < 0.2) {
        split += 0.4;
    }
    Pair {
        pocket,
        pipes: [first, second],
        bolts: [edge, (first + outer[0] + second - outer[1]) / 2.0, last],
        length: last + edge,
        split,
        bolt_length: standard_bolt_length(round(2.0 * r.thickness + r.gap + pocket.height + 1.0)),
    }
}

fn parallel(r: &Request, origin_x: f64) -> [Vec<Step>; 2] {
    let l = pair(r);
    let (t, w) = (r.thickness, r.width);
    let through = w + 2.0 * OVERRUN;
    let axis_y = l.split + r.gap / 2.0;
    let bolt_hole = r.hardware.hole + r.clearance;
    let tallest = r.bore(0).max(r.bore(1)) + t + r.gap + 2.0 * OVERRUN;
    // One half: ears from `y0` to `y1` that reach past the split, both rings, then everything
    // beyond the split at `cut_from` removed at once.
    let half = |name: &str, y0: f64, y1: f64, cut_from: f64| {
        let mut out = vec![box_step(true, Some(name), [origin_x, y0, 0.0], [l.length, y1 - y0, w], None)];
        for (i, x) in l.pipes.iter().enumerate() {
            let at = [origin_x + x, axis_y, 0.0];
            out.push(cylinder_step(at, 2.0 * (r.bore(i) + t), w, None, "join"));
        }
        let size = [l.length + 2.0 * OVERRUN, tallest, through];
        out.push(box_step(false, None, [origin_x - OVERRUN, cut_from, -OVERRUN], size, Some("cut")));
        for (i, x) in l.pipes.iter().enumerate() {
            let at = [origin_x + x, axis_y, -OVERRUN];
            out.push(cylinder_step(at, 2.0 * r.bore(i), through, None, "cut"));
        }
        out
    };

    let bottom = l.split + r.gap;
    let mut base = half(PARALLEL[0], 0.0, l.split + r.gap / 4.0, l.split);
    let mut cap = half(PARALLEL[1], bottom - r.gap / 4.0, bottom + t, bottom - tallest);
    for x in l.bolts {
        let (x, z) = (origin_x + x, w / 2.0);
        let seat = [x, l.split - t - l.pocket.height, z];
        base.extend(prism_y(seat, &l.pocket.slot(w - z + OVERRUN), l.pocket.height, "cut"));
        base.push(cylinder_step([x, -OVERRUN, z], bolt_hole, l.split + 2.0 * OVERRUN, Some("Y"), "cut"));
        cap.push(cylinder_step([x, bottom - OVERRUN, z], bolt_hole, t + 2.0 * OVERRUN, Some("Y"), "cut"));
    }
    [base, cap]
}

/// Sizes of a crossed clamp.
struct Stack {
    pocket: Pocket,
    /// Bolt axes, from the middle along X and Z.
    bolt: f64,
    side: f64,
    /// Thickness of the four halves from pipe 1 to pipe 2.
    halves: [f64; 4],
    bolt_length: f64,
}

fn stack(r: &Request) -> Stack {
    let pocket = pocket(&r.hardware, r.clearance);
    let bolt = r.bore(0).max(r.bore(1)) + FLOOR + pocket.flats.max(r.hardware.hole + r.clearance) / 2.0;
    let edge = (r.hardware.washer / 2.0).max(pocket.corners / 2.0 + POCKET_MARGIN);
    // The two inner halves back each other, so together they are as thick as two walls need.
    let inner = (r.thickness / 2.0).max(FLOOR);
    let groove = |pipe: usize| r.bore(pipe) - r.gap / 2.0;
    let halves = [
        (r.thickness + groove(0)).max(pocket.height + FLOOR + 1.0),
        inner + groove(0),
        inner + groove(1),
        r.thickness + groove(1),
    ];
    let grip = halves.iter().sum::<f64>() + 2.0 * r.gap - pocket.height + r.hardware.nut_height;
    Stack {
        pocket,
        bolt,
        side: 2.0 * (bolt + edge),
        halves,
        // a washer under the head and a full nut
        bolt_length: standard_bolt_length(round(grip + 2.0)),
    }
}

fn crossed(r: &Request, origin_x: f64) -> [Vec<Step>; 4] {
    let l = stack(r);
    let bolt_hole = r.hardware.hole + r.clearance;
    let mut y = 0.0;
    std::array::from_fn(|i| {
        let pipe = i / 2;
        let height = l.halves[i];
        // the groove is on the +Y side of the first half around each pipe
        let groove_up = i % 2 == 0;
        let (x0, y0) = if r.print_layout {
            (origin_x + i as f64 * (l.side + PRINT_SPACE), 0.0)
        } else {
            (origin_x, y)
        };
        y += height + if groove_up { r.gap } else { 0.0 };
        let mid = l.side / 2.0;
        let axis_y = if groove_up { y0 + height + r.gap / 2.0 } else { y0 - r.gap / 2.0 };
        let mut out = vec![box_step(true, Some(CROSSED[i]), [x0, y0, 0.0], [l.side, height, l.side], None)];
        let (from, axis) = if pipe == 1 && !r.print_layout {
            ([x0 - OVERRUN, axis_y, mid], "X")
        } else {
            ([x0 + mid, axis_y, -OVERRUN], "Z")
        };
        out.push(cylinder_step(from, 2.0 * r.bore(pipe), l.side + 2.0 * OVERRUN, Some(axis), "cut"));
        for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let at = [x0 + mid + u * l.bolt, y0 - OVERRUN, mid + v * l.bolt];
            out.push(cylinder_step(at, bolt_hole, height + 2.0 * OVERRUN, Some("Y"), "cut"));
            if i == 0 {
                out.extend(prism_y(at, &l.pocket.hexagon(), l.pocket.height + OVERRUN, "cut"));
            }
        }
        out
    })
}

/// The steps for each part. Each list creates its own body.
pub fn steps(r: &Request, origin_x: f64) -> Vec<(&'static str, Vec<Step>)> {
    if r.crossed {
        CROSSED.into_iter().zip(crossed(r, origin_x)).collect()
    } else {
        PARALLEL.into_iter().zip(parallel(r, origin_x)).collect()
    }
}

pub fn reply(r: &Request, bodies: &[String]) -> Value {
    let (count, length, distance, notes) = if r.crossed {
        let l = stack(r);
        let distance = l.halves[1] + l.halves[2] + r.gap;
        (4, l.bolt_length, distance, [
            "Print every half with its pipe upright, as the print layout places them: no supports, and the layers run around the pipe.",
            "The four bolts run through all halves, with the nuts in the pockets behind pipe 1. If that length is not sold for the bolt, choose a thicker bolt or cut a threaded rod.",
        ])
    } else {
        (3, pair(r).bolt_length, r.spacing, [
            "Print both halves flat on Z = 0 as oriented, so the layers run around the rings; the nuts slide into the base from the top without supports.",
            "The halves stay apart by the gap when the clamp grips. The bolt between the pipes holds both, so pipes that differ from their nominal size may need a liner.",
        ])
    };
    json!({
        "bodies": bodies,
        "arrangement": if r.crossed { "crossed" } else { "parallel" },
        "bore_diameters": [round(2.0 * r.bore(0)), round(2.0 * r.bore(1))],
        "axis_distance": round(distance),
        "bolt": r.bolt.to_uppercase(),
        "bolt_count": count,
        "bolt_length": length,
        "notes": notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::{Model, X, Y, Z};

    fn err(params: Value) -> &'static str {
        let PlanError::Field { field, .. } = request(&params).unwrap_err();
        field
    }

    fn models(r: &Request) -> Vec<Model> {
        steps(r, 0.0).iter().map(|(_, s)| Model::new(s)).collect()
    }

    /// Whether a rod of this radius along `axis` misses every part.
    fn rod_fits(parts: &[Model], at: [f64; 3], axis: [f64; 3], radius: f64, length: f64) -> bool {
        (0..24).all(|i| {
            let (s, c) = (f64::from(i) * 15.0_f64).to_radians().sin_cos();
            let (a, b) = if axis == Z { (X, Y) } else if axis == X { (Y, Z) } else { (Z, X) };
            let p: [f64; 3] = std::array::from_fn(|k| at[k] + radius * (c * a[k] + s * b[k]));
            parts.iter().all(|m| m.clear(p, axis, length))
        })
    }

    const BOLT_SIZES: [f64; 9] = [3.0, 4.0, 5.0, 6.0, 8.0, 3.51, 4.17, 4.83, 6.35];

    #[test]
    fn parallel_pipes_and_bolts_fit_every_size() {
        for (bolt, d) in BOLTS.iter().zip(BOLT_SIZES) {
            for (a, b, gap) in [(6.0, 6.0, 4.0), (25.0, 25.0, 2.0), (100.0, 6.0, 0.5)] {
                let r = request(&json!({"bolt": bolt, "pipe_diameter_1": a, "pipe_diameter_2": b, "gap": gap})).unwrap();
                let (l, m) = (pair(&r), models(&r));
                let y = l.split + gap / 2.0;
                for (x, pipe) in l.pipes.iter().zip([a, b]) {
                    assert!(rod_fits(&m, [*x, y, -5.0], Z, pipe / 2.0 - 0.01, 30.0), "{bolt} {a} {b}: pipe");
                }
                for x in l.bolts {
                    assert!(rod_fits(&m, [x, -80.0, 10.0], Y, d / 2.0, 200.0), "{bolt} {a} {b}: bolt");
                    // the nut has the full wall in front of it
                    assert!(m[0].solid([x + r.hardware.hole / 2.0 + 0.6, l.split - r.thickness + 0.1, 10.0]));
                    assert!(m[0].solid([x + r.hardware.hole / 2.0 + 0.6, l.split - 0.1, 10.0]));
                }
                assert!(l.split - r.thickness - l.pocket.height >= FLOOR - 1e-9);
            }
        }
    }

    #[test]
    fn the_halves_meet_each_other_at_the_gap() {
        let r = request(&json!({"gap": 1.5})).unwrap();
        let (l, m) = (pair(&r), models(&r));
        let at = [0.5, -50.0, 1.0];
        let (base, cap) = (m[0].runs(at, Y, 120.0), m[1].runs(at, Y, 120.0));
        assert_eq!((base.len(), cap.len()), (1, 1));
        assert!((cap[0].0 - base[0].1 - 1.5).abs() < 0.05);
        assert!((base[0].1 - 50.0 - l.split).abs() < 0.05);
    }

    #[test]
    fn crossed_pipes_and_bolts_fit_every_size() {
        for (bolt, d) in BOLTS.iter().zip(BOLT_SIZES) {
            for (a, b, t) in [(6.0, 6.0, 3.0), (25.0, 25.0, 5.0), (60.0, 8.0, 5.0), (8.0, 60.0, 5.0)] {
                let r = request(&json!({"arrangement": "crossed", "bolt": bolt, "thickness": t,
                    "pipe_diameter_1": a, "pipe_diameter_2": b})).unwrap();
                let (l, m) = (stack(&r), models(&r));
                let mid = l.side / 2.0;
                let y1 = l.halves[0] + r.gap / 2.0;
                let y2 = y1 + r.gap + l.halves[1] + l.halves[2];
                let long = l.side + 10.0;
                assert!(rod_fits(&m, [mid, y1, -5.0], Z, a / 2.0 - 0.01, long), "{bolt} {a} {b}: pipe 1");
                assert!(rod_fits(&m, [-5.0, y2, mid], X, b / 2.0 - 0.01, long), "{bolt} {a} {b}: pipe 2");
                assert!((reply(&r, &[])["axis_distance"].as_f64().unwrap() - (y2 - y1)).abs() < 1e-9);
                for (x, z) in [(-1.0, -1.0), (1.0, 1.0)] {
                    let at = [mid + x * l.bolt, -5.0, mid + z * l.bolt];
                    assert!(rod_fits(&m, at, Y, d / 2.0, 200.0), "{bolt} {a} {b}: bolt");
                }
                // the nut cannot fall into the groove, and has a floor to pull on
                let nut = [mid - l.bolt + l.pocket.flats / 2.0 + 0.1, l.pocket.height / 2.0, mid - l.bolt];
                assert!(m[0].runs(nut, X, 1.5) == vec![(0.003, 1.5)], "{bolt} {a} {b}: pocket wall");
                assert!(l.halves[0] - l.pocket.height >= FLOOR);
                // the bolt reaches through the nut
                let end = l.halves.iter().sum::<f64>() + 2.0 * r.gap - l.bolt_length;
                assert!(end <= l.pocket.height - r.hardware.nut_height - 0.9, "{bolt} {a} {b}: bolt length");
            }
        }
    }

    #[test]
    fn default_sizes_name_the_bolts_to_buy() {
        let out = |p: Value| reply(&request(&p).unwrap(), &[]);
        let side = out(json!({}));
        assert_eq!((&side["bolt_count"], &side["bolt_length"]), (&json!(3), &json!(20.0)));
        assert_eq!(side["axis_distance"], json!(45.0));
        let cross = out(json!({"arrangement": "crossed"}));
        assert_eq!((&cross["bolt_count"], &cross["bolt_length"]), (&json!(4), &json!(70.0)));
        assert_eq!(cross["axis_distance"], json!(30.0));
    }

    #[test]
    fn the_print_layout_stands_every_groove_upright_and_apart() {
        let r = request(&json!({"arrangement": "crossed", "layout": "print", "pipe_diameter_2": 16.0})).unwrap();
        let l = stack(&r);
        for (i, m) in models(&r).iter().enumerate() {
            let x0 = i as f64 * (l.side + PRINT_SPACE);
            // the groove is open from top to bottom, right at the split
            let y = if i % 2 == 0 { l.halves[i] - 0.1 } else { 0.1 };
            assert!(m.clear([x0 + l.side / 2.0, y, -1.0], Z, l.side + 2.0), "half {i}");
            assert!(m.solid([x0 + 0.5, 1.0, 0.5]) && !m.solid([x0 - 0.5, 1.0, 0.5]), "half {i}");
        }
    }

    #[test]
    fn rejects_inconsistent_sizes_by_field() {
        assert_eq!(err(json!({"bolt": "m8", "width": 15.0})), "width");
        assert_eq!(err(json!({"spacing": 40.0})), "spacing");
        assert_eq!(err(json!({"arrangement": "crossed", "pipe_diameter_1": 100.0, "pipe_diameter_2": 100.0})), "pipe_diameter_1");
        // what only matters for the other arrangement is ignored
        assert!(request(&json!({"arrangement": "crossed", "spacing": 40.0, "width": 10.0, "bolt": "m8"})).is_ok());
    }

    #[test]
    fn hostile_params_never_panic() {
        for params in [
            json!(null),
            json!([]),
            json!({"pipe_diameter_1": "25"}),
            json!({"pipe_diameter_2": 1e308}),
            json!({"spacing": -1.0}),
            json!({"arrangement": "angled"}),
            json!({"layout": 1}),
            json!({"bolt": "m10"}),
        ] {
            assert!(request(&params).is_err(), "{params}");
        }
    }
}
