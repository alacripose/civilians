//! Width check for the walked route on `main`.
//!
//! Reads the blockout geometry from `civilians_core::level::test_facility()` and measures the
//! free width of every passage on the walked route, then subtracts the body diameter
//! (`2 * BODY_RADIUS` = 0.56 m). A passage passes when the clear width is at least the body
//! diameter and fails with its two bounding coordinates when it is not.
//!
//! The gallery north strip is kept as the deliberately refused passage: the no-teleport walk test
//! cannot use it (the body stops at the north wall), so this check must fail there and pass on
//! the passages the walk does use.

use civilians_core::level::test_facility;
use civilians_core::motion::BODY_RADIUS;
use civilians_core::world::{Brush, World, KIND_LADDER, KIND_SOLID};
use std::process::ExitCode;

const BODY_DIAMETER: f64 = 2.0 * BODY_RADIUS;
const EPS: f64 = 1e-4;
const STEP: f64 = 1e-3;

#[derive(Clone, Copy)]
enum Axis {
    X,
    Z,
}

impl Axis {
    fn label(self) -> &'static str {
        match self {
            Axis::X => "x",
            Axis::Z => "z",
        }
    }
}

struct Passage {
    name: &'static str,
    /// A point on the passage cross-line, in the horizontal plane [x, z].
    at: [f64; 2],
    /// Floor height of the passage, in metres.
    feet_y: f64,
    /// Axis along which the width is measured.
    axis: Axis,
    /// Largest width searched, in metres.
    reach: f64,
}

const PASSAGES: &[Passage] = &[
    Passage {
        name: "corridor B",
        at: [0.0, 0.0],
        feet_y: 0.0,
        axis: Axis::X,
        reach: 4.0,
    },
    Passage {
        name: "intake north door (index 0)",
        at: [0.0, 4.0],
        feet_y: 0.0,
        axis: Axis::X,
        reach: 4.0,
    },
    Passage {
        name: "machine hall south door (index 1)",
        at: [0.0, -4.0],
        feet_y: 0.0,
        axis: Axis::X,
        reach: 4.0,
    },
    Passage {
        name: "link west threshold (index 3)",
        at: [7.0, -12.0],
        feet_y: 0.0,
        axis: Axis::Z,
        reach: 4.0,
    },
    Passage {
        name: "machine hall to stairwell link corridor",
        at: [10.0, -12.0],
        feet_y: 0.0,
        axis: Axis::Z,
        reach: 4.0,
    },
    Passage {
        name: "link east threshold (index 4)",
        at: [13.0, -12.0],
        feet_y: 0.0,
        axis: Axis::Z,
        reach: 4.0,
    },
    Passage {
        name: "pump-house leaf (index 2)",
        at: [-7.0, -9.0],
        feet_y: 0.0,
        axis: Axis::Z,
        reach: 4.0,
    },
    Passage {
        name: "gallery door (index 5)",
        at: [20.7, -12.75],
        feet_y: 3.9,
        axis: Axis::Z,
        reach: 4.0,
    },
    Passage {
        name: "gallery north strip",
        at: [20.1, -13.55],
        feet_y: 3.9,
        axis: Axis::Z,
        reach: 2.0,
    },
];

struct Bound {
    coord: f64,
    kind: &'static str,
    brush: Brush,
}

fn span(b: &Brush, axis: Axis) -> (f64, f64) {
    match axis {
        Axis::X => (b.min[0] as f64, b.max[0] as f64),
        Axis::Z => (b.min[2] as f64, b.max[2] as f64),
    }
}

fn other_span(b: &Brush, axis: Axis) -> (f64, f64) {
    match axis {
        Axis::X => (b.min[2] as f64, b.max[2] as f64),
        Axis::Z => (b.min[0] as f64, b.max[0] as f64),
    }
}

fn sample_axis(p: &Passage) -> f64 {
    match p.axis {
        Axis::X => p.at[0],
        Axis::Z => p.at[1],
    }
}

fn sample_other(p: &Passage) -> f64 {
    match p.axis {
        Axis::X => p.at[1],
        Axis::Z => p.at[0],
    }
}

fn floor_at(w: &World, p: &Passage, coord: f64) -> bool {
    let other = sample_other(p);
    w.brushes.iter().any(|b| {
        if b.kind != KIND_SOLID {
            return false;
        }
        if ((b.max[1] as f64) - p.feet_y).abs() > 0.01 || (b.min[1] as f64) >= p.feet_y - 0.01 {
            return false;
        }
        let (o0, o1) = other_span(b, p.axis);
        let (a0, a1) = span(b, p.axis);
        o0 - EPS <= other && other <= o1 + EPS && a0 - EPS <= coord && coord <= a1 + EPS
    })
}

fn ladder_hole(w: &World, p: &Passage, coord: f64) -> Option<(f64, f64)> {
    let other = sample_other(p);
    for b in &w.brushes {
        if b.kind != KIND_LADDER {
            continue;
        }
        let (o0, o1) = other_span(b, p.axis);
        if !(o0 - EPS <= other && other <= o1 + EPS) {
            continue;
        }
        let (a0, a1) = span(b, p.axis);
        if (a0 - coord).abs() <= 0.01 || (a1 - coord).abs() <= 0.01 {
            return Some((a0, a1));
        }
    }
    None
}

struct Measure {
    width: f64,
    lo: f64,
    hi: f64,
    lo_bound: Bound,
    hi_bound: Bound,
    lo_is_obstacle: bool,
    hi_is_obstacle: bool,
}

fn measure(w: &World, p: &Passage) -> Result<Measure, String> {
    let s = sample_axis(p);
    let other = sample_other(p);
    // The body is checked at standing height, above the floor and below the ceiling.
    let y0 = p.feet_y + 0.15;
    let y1 = p.feet_y + 1.60;

    let mut lo_obs: Option<(f64, Brush)> = None;
    let mut hi_obs: Option<(f64, Brush)> = None;
    for b in &w.brushes {
        if b.kind != KIND_SOLID {
            continue;
        }
        if (b.max[1] as f64) <= y0 || (b.min[1] as f64) >= y1 {
            continue;
        }
        let (o0, o1) = other_span(b, p.axis);
        if !(o0 - EPS <= other && other <= o1 + EPS) {
            continue;
        }
        let (a0, a1) = span(b, p.axis);
        if a0 - EPS <= s && s <= a1 + EPS {
            return Err(format!(
                "sample at ({:.2}, {:.2}) is inside a solid brush [{:.2}..{:.2}] on {}",
                p.at[0], p.at[1], a0, a1, p.axis.label()
            ));
        }
        if a1 <= s + EPS && s - a1 <= p.reach {
            let near = s - a1;
            if lo_obs.as_ref().map(|(d, _)| near < *d).unwrap_or(true) {
                lo_obs = Some((near, *b));
            }
        }
        if a0 >= s - EPS && a0 - s <= p.reach {
            let near = a0 - s;
            if hi_obs.as_ref().map(|(d, _)| near < *d).unwrap_or(true) {
                hi_obs = Some((near, *b));
            }
        }
    }

    // Floor support under the sample: the contiguous slab span that holds the body up.
    let mut floor_lo = s;
    let mut floor_hi = s;
    let mut floor_lo_brush: Option<Brush> = None;
    let mut floor_hi_brush: Option<Brush> = None;
    for _ in 0..8 {
        let mut grew = false;
        for b in &w.brushes {
            if b.kind != KIND_SOLID {
                continue;
            }
            if ((b.max[1] as f64) - p.feet_y).abs() > 0.01 || (b.min[1] as f64) >= p.feet_y - 0.01 {
                continue;
            }
            let (o0, o1) = other_span(b, p.axis);
            if !(o0 - EPS <= other && other <= o1 + EPS) {
                continue;
            }
            let (a0, a1) = span(b, p.axis);
            if a1 < floor_lo - EPS || a0 > floor_hi + EPS {
                continue;
            }
            if a0 < floor_lo - EPS {
                floor_lo = a0;
                floor_lo_brush = Some(*b);
                grew = true;
            }
            if a1 > floor_hi + EPS {
                floor_hi = a1;
                floor_hi_brush = Some(*b);
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    if !floor_at(w, p, s) {
        return Err(format!(
            "no floor at ({:.2}, {:.2}) at height {:.2}",
            p.at[0], p.at[1], p.feet_y
        ));
    }
    // Step the floor span inward to the actual edges (the brushes above are exact, so this
    // only guards against rounding).
    while floor_lo + STEP < s && !floor_at(w, p, floor_lo + STEP) {
        floor_lo += STEP;
    }
    while floor_hi - STEP > s && !floor_at(w, p, floor_hi - STEP) {
        floor_hi -= STEP;
    }

    let (lo, lo_bound, lo_is_obstacle) = match &lo_obs {
        Some((_, b)) if span(b, p.axis).1 > floor_lo => {
            let coord = span(b, p.axis).1;
            (
                coord,
                Bound {
                    coord,
                    kind: "solid face",
                    brush: *b,
                },
                true,
            )
        }
        _ => {
            let b = floor_lo_brush.ok_or_else(|| {
                format!("no floor brush at the low edge of {}", p.name)
            })?;
            (
                floor_lo,
                Bound {
                    coord: floor_lo,
                    kind: "floor edge",
                    brush: b,
                },
                false,
            )
        }
    };
    let (hi, hi_bound, hi_is_obstacle) = match &hi_obs {
        Some((_, b)) if span(b, p.axis).0 < floor_hi => {
            let coord = span(b, p.axis).0;
            (coord, Bound { coord, kind: "solid face", brush: *b }, true)
        }
        _ => {
            let b = floor_hi_brush.ok_or_else(|| {
                format!("no floor brush at the high edge of {}", p.name)
            })?;
            (floor_hi, Bound { coord: floor_hi, kind: "floor edge", brush: b }, false)
        }
    };

    Ok(Measure {
        width: hi - lo,
        lo,
        hi,
        lo_bound,
        hi_bound,
        lo_is_obstacle,
        hi_is_obstacle,
    })
}

impl Bound {
    fn text(&self, axis: Axis) -> String {
        let (a0, a1) = span(&self.brush, axis);
        format!(
            "{} {}={:.2} (brush {} {:.2}..{:.2})",
            self.kind,
            axis.label(),
            self.coord,
            axis.label(),
            a0,
            a1
        )
    }
}

fn main() -> ExitCode {
    let w = test_facility();
    let mut fails = 0usize;
    println!(
        "body diameter {:.2} m (BODY_RADIUS {:.2} m x2); {} passages on the walked route",
        BODY_DIAMETER, BODY_RADIUS, PASSAGES.len()
    );
    for p in PASSAGES {
        match measure(&w, p) {
            Err(e) => {
                fails += 1;
                eprintln!("FAIL {}: {e}", p.name);
            }
            Ok(m) => {
                let clearance = m.width - BODY_DIAMETER;
                let pass = clearance >= -EPS;
                if !pass {
                    fails += 1;
                }
                let mut lo_text = m.lo_bound.text(p.axis);
                let mut hi_text = m.hi_bound.text(p.axis);
                if !m.lo_is_obstacle {
                    if let Some((h0, h1)) = ladder_hole(&w, p, m.lo) {
                        lo_text.push_str(&format!(
                            "; ladder hole {} {:.2}..{:.2}",
                            p.axis.label(),
                            h0,
                            h1
                        ));
                    }
                }
                if !m.hi_is_obstacle {
                    if let Some((h0, h1)) = ladder_hole(&w, p, m.hi) {
                        hi_text.push_str(&format!(
                            "; ladder hole {} {:.2}..{:.2}",
                            p.axis.label(),
                            h0,
                            h1
                        ));
                    }
                }
                if pass {
                    println!(
                        "PASS {}: free width {:.2} m ({} {:.2}..{:.2}), body {:.2} m, clearance +{:.2} m",
                        p.name,
                        m.width,
                        p.axis.label(),
                        m.lo,
                        m.hi,
                        BODY_DIAMETER,
                        clearance
                    );
                } else {
                    eprintln!(
                        "FAIL {}: free width {:.2} m between {} and {}; body diameter {:.2} m; clearance {:.2} m ({:.2} m short). The strip is narrower than the body.",
                        p.name,
                        m.width,
                        lo_text,
                        hi_text,
                        BODY_DIAMETER,
                        clearance,
                        -clearance
                    );
                }
            }
        }
    }
    println!("width check: {} pass, {} fail", PASSAGES.len() - fails, fails);
    if fails == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
