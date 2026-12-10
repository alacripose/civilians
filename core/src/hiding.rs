//! Hiding and evasion, as conditions and not as a switch. `civilians_game_contract.md:481`-`:498`.
//!
//! The contract says hiding is governed by physical and sensory conditions and must not become a
//! universal binary state, and that different threats read a hiding space differently because of
//! what their own body can do. This module is that: a place is a clearance, a cover, an echo and a
//! connection to the air, and "hidden" is a pair of numbers read against a threshold by a body
//! that has a capability of its own.
//!
//! The detection factors of `:485`-`:494`, one by one:
//!
//! | line | factor | where it is here |
//! |---|---|---|
//! | `:487` | line of sight | `sees`: a thin probe down the ray, plus `Spot::cover` |
//! | `:488` | noise | `Exposure::sound`: the place's own echo, movement, and the air |
//! | `:489` | movement | `Ctx::moving` raises both sight and sound |
//! | `:490` | physical reach | `Spot::fits`: a body is refused by a clearance under its own |
//! | `:491` | prior search history | `Ctx::searched`: a place already looked in is looked at harder |
//! | `:492` | threat capabilities | `Capability`: a tall body loses sight into a low place, a helper does not |
//! | `:493` | environmental obstructions | `Spot::cover` |
//! | `:494` | ventilation and connected passages | `Spot::vent` carries sound |
//!
//! `:496` no hiding space here is a flag: `exposure` returns two numbers in `(0, 1)` and the body
//! that reads them decides. `:498` a low place is not the same place to a tall body and a small
//! one, and the tests measure that difference rather than assert it.

use crate::world::World;

/// What a body can do besides walk: this is what makes two threats read one place differently.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Capability {
    /// The entity: 1.95 m standing, folds to 0.82 m, and its head is where it stands.
    StandsTall,
    /// A helper: small, and it can put itself into a low place and look along it.
    Probes,
}

/// The clearance above which a body does not have to fold, and below which a tall body loses its
/// view of the floor of a place. `:492`, `:490`.
pub const TALL_EYE: f64 = 1.6;
/// Above this the place is seen. `:496` there is a threshold, and it is a number, not a flag.
pub const SEEN: f64 = 0.5;

/// One place a body can hide in. Every field is a physical or sensory condition.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    /// The place on the floor.
    pub at: [f64; 3],
    /// A free point outside it and the way to face to walk in: how the civilian enters.
    pub approach: [f64; 3],
    /// How near counts as being in it.
    pub radius: f64,
    /// Clear height over the floor.
    pub clear: f64,
    /// 0..1: how much of a sight line the place itself breaks.
    pub cover: f64,
    /// 0..1: how much noise the place makes by itself.
    pub echo: f64,
    /// The place is joined to the air of the building.
    pub vent: bool,
    /// 0..1: how much a body that can look into things gains over one that cannot.
    pub probe_gain: f64,
}

impl Spot {
    /// Whether a body of this clearance can be in the place at all. `:490` physical reach.
    pub fn fits(&self, body: f64) -> bool {
        self.clear >= body
    }

    /// Whether a body's feet are inside the place, given the height it is holding. `:483`.
    pub fn holds(&self, feet: [f64; 3], body: f64) -> bool {
        let dx = feet[0] - self.at[0];
        let dz = feet[2] - self.at[2];
        (dx * dx + dz * dz).sqrt() < self.radius
            && (feet[1] - self.at[1]).abs() < 0.8
            && self.fits(body)
    }
}

/// The four places the facility offers a body that wants not to be seen. Each is real geometry:
/// a corner behind a bunk, the service stub behind the low hatch, the crawl duct, and the corner
/// of the ruined wing behind a fallen slab.
pub const SPOTS: [Spot; 4] = [
    // A bare corner of the intake hall: the worst place here, because nothing stands between it
    // and the length of the room. `:483` a place is good or bad by its conditions, and this one
    // has no cover, so the test can state that a bad place is a bad reading and not a label.
    Spot {
        at: [-4.2, 0.0, 4.7],
        approach: [-2.6, 0.0, 5.9],
        radius: 0.6,
        clear: 3.3,
        cover: 0.15,
        echo: 0.1,
        vent: false,
        probe_gain: 0.1,
    },
    Spot {
        at: [-6.9, 0.0, 10.6],
        approach: [-5.2, 0.0, 10.6],
        radius: 0.55,
        clear: 1.3,
        cover: 0.8,
        echo: 0.1,
        vent: true,
        probe_gain: 0.45,
    },
    Spot {
        at: [10.5, 0.0, -9.2],
        approach: [7.6, 0.0, -9.2],
        radius: 0.6,
        clear: 1.15,
        cover: 0.7,
        echo: 0.2,
        vent: true,
        probe_gain: 0.4,
    },
    Spot {
        at: [-5.0, 0.0, 21.6],
        approach: [-2.6, 0.0, 19.6],
        radius: 0.7,
        clear: 3.3,
        cover: 0.4,
        echo: 0.1,
        vent: false,
        probe_gain: 0.15,
    },
];

/// What the body looking is doing, and what it already knows. `:489`, `:491`.
#[derive(Clone, Copy, Debug)]
pub struct Ctx {
    /// How far the looking body is from the place.
    pub distance: f64,
    /// The civilian is moving inside the place.
    pub moving: bool,
    /// This place has been searched before, so the body knows where to look.
    pub searched: bool,
    /// A helper is in the place with the civilian. `:1424` a helper sometimes interferes: it is
    /// in the way, it is noisy, and what it sees it can report.
    pub helper_near: bool,
}

/// How visible and how audible a place makes the body inside it. Two numbers, never a flag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exposure {
    pub sight: f64,
    pub sound: f64,
}

impl Default for Exposure {
    fn default() -> Self {
        Exposure { sight: 1.0, sound: 1.0 }
    }
}

/// Read a place against a body. `:496` this is the whole of it: no early return, no boolean.
pub fn exposure(spot: &Spot, cap: Capability, ctx: &Ctx) -> Exposure {
    let near = (1.0 - ctx.distance / 12.0).clamp(0.15, 1.0);
    let mut sight = (1.0 - spot.cover) * near;
    if ctx.moving {
        sight += 0.25;
    }
    // A place that has been searched is a place the body knows how to look at, and a low place
    // that has been searched is a place it now knows to look down into. `:491`, `:1424`.
    if ctx.searched {
        sight += if spot.clear < TALL_EYE { 0.55 } else { 0.3 };
    }
    match cap {
        Capability::StandsTall => {
            // A tall body stands outside a low place and sees its mouth, not its floor. Even when
            // it has been in before, the view is worse than a body that can go in. `:492`, `:498`.
            if spot.clear < TALL_EYE && !ctx.searched {
                sight *= 0.45;
            }
        }
        Capability::Probes => sight += spot.probe_gain,
    }
    let mut sound = (spot.echo
        + if ctx.moving { 0.3 } else { 0.0 }
        + if spot.vent { 0.15 } else { 0.0 })
    .clamp(0.0, 1.0);
    if ctx.helper_near {
        // A helper in the place is a body in the way that can be seen from outside it, and what it
        // sees it can report: the place stops being a place. `:1424`.
        sight += 0.45;
        sound = (sound + 0.3).clamp(0.0, 1.0);
    }
    Exposure {
        sight: sight.clamp(0.0, 1.0),
        sound,
    }
}

/// The places that have been looked into. `:491` prior search history, and `:1424` a helper
/// exposes a hiding place: what a helper found stays found for the body that could not reach it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hiding {
    pub searched: [bool; SPOTS.len()],
}

impl Hiding {
    /// Every helper that comes within arm's length of a place has looked into it. `:1424`.
    pub fn sweep(&mut self, places: &[[f64; 3]]) {
        for place in places {
            for (i, spot) in SPOTS.iter().enumerate() {
                let dx = place[0] - spot.at[0];
                let dz = place[2] - spot.at[2];
                if (dx * dx + dz * dz).sqrt() < spot.radius + 0.5 {
                    self.searched[i] = true;
                }
            }
        }
    }
}

/// Whether a body at `from` can make out a civilian at `to`, down the ray and through the place
/// the civilian is in. `:483` physical and sensory conditions, `:487` line of sight.
pub fn sees(world: &World, from: [f64; 3], to: [f64; 3], cap: Capability, moving: bool) -> bool {
    let dx = to[0] - from[0];
    let dz = to[2] - from[2];
    let flat = (dx * dx + dz * dz).sqrt();
    // A wall leaf is 0.2-0.3 m thick and a body is a metre and a half tall: a sight line sampled
    // every half metre steps over the leaf and reports the wall as open, and one taken at knee
    // height sees under a barrier the body cannot see past. Measured 2026-12-10: an entity looked
    // through the ruined wing's partition and walked at a wall for forty seconds.
    let steps = 8.max((flat / 0.12) as usize);
    for i in 1..steps {
        let t = i as f64 / steps as f64;
        let x = from[0] + dx * t;
        let z = from[2] + dz * t;
        let y = from[1] + 1.2;
        if world.solid_at(x as f32, y as f32, z as f32) {
            return false;
        }
    }
    // In the open, a body is seen. In a place, the place decides. `:496`.
    let Some(i) = world.hide_spot() else {
        return true;
    };
    let spot = &SPOTS[i];
    let ctx = Ctx {
        distance: flat,
        moving,
        searched: world.hiding.searched[i],
        helper_near: world.helper_near(),
    };
    exposure(spot, cap, &ctx).sight > SEEN
}
