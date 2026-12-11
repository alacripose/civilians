//! The authoritative world.
//!
//! Representation chosen by the Phase 0 prototype: **solid box brushes**,
//! authored in Rust, used for two jobs at once — collision for the civilian and
//! occlusion for sound. There is no separate navmesh, no navigation graph and no
//! render-side truth: the renderer draws the brush list this file owns
//! (`brush_pack`).
//!
//! Doors, ladders and lamps are brushes with a kind. A door's collider shrinks
//! along its long axis as it slides open, which is also how the renderer moves
//! its mesh, so state and picture cannot disagree.
//!
//! # The body is not this file's
//!
//! The movement is `core/src/motion.rs` — the family's controller, ported. This
//! file is the **seam** the port asks for: it answers the four questions the
//! movement makes of the geometry ([`motion::Collision`]) and it owns the pose,
//! the look and the doors. Nothing here integrates velocity; that was the
//! duplicate `AGENTS.md:32` does not allow.

use crate::machines::Machines;
use crate::motion;

pub const KIND_SOLID: u8 = 0;
pub const KIND_DOOR: u8 = 1;
pub const KIND_LADDER: u8 = 2;
pub const KIND_LAMP: u8 = 3;

pub const MAT_CONCRETE: u8 = 0;
pub const MAT_STEEL: u8 = 1;
pub const MAT_GRATE: u8 = 2;
pub const MAT_DOOR: u8 = 3;
pub const MAT_LAMP: u8 = 4;

// **District vocabulary.** `contracts/civilians_game_contract.md:1343` asks a district to
// carry its own wall, door and light identity. A district is a material for its walls, a
// material for its lamps and a sign by its door, so the difference is in the world and not
// in a label the page draws over it (`:285` allows no screen element).
pub const MAT_PUMP: u8 = 5;
pub const MAT_FOUNDRY: u8 = 6;
pub const MAT_RUINED: u8 = 7;
/// Institutional signage: a plaque beside a door and a plan on a wall, `:279-287`.
pub const MAT_SIGN: u8 = 8;
pub const MAT_MAP: u8 = 9;
/// Lamp materials, one per district's light: sodium, cold working light, emergency red.
pub const MAT_LAMP_SODIUM: u8 = 10;
pub const MAT_LAMP_COOL: u8 = 11;
pub const MAT_LAMP_RED: u8 = 12;
/// A district's door leaf, so the door is part of its vocabulary and not one shared colour.
pub const MAT_DOOR_PUMP: u8 = 13;
pub const MAT_DOOR_FOUNDRY: u8 = 14;

// **Personal spaces.** `civilians_game_contract.md:1386` asks for personal spaces, and `:1397`
// asks a location to carry history without an exposition scene. A place carries it with what is
// in it: a bunk, a coat, a tin, a broom. These materials are the belongings, and no material here
// is signage, because no words may be written into the world (`:1385`: none are invented).
pub const MAT_PERSONAL_WOOD: u8 = 15;
pub const MAT_PERSONAL_CLOTH: u8 = 16;
pub const MAT_PERSONAL_TIN: u8 = 17;
/// A low, warm light for a room somebody keeps for themselves.
pub const MAT_LAMP_PERSONAL: u8 = 18;

// **Institutional traces.** `civilians_game_contract.md:1387` asks for traces of the institution.
// A trace is a count in the world: a peg in a slot, a card in a rack, a locker left open. No words,
// so nothing here is a name or a number written on a board.
pub const MAT_TRACE_BOARD: u8 = 19;
pub const MAT_TRACE_PEG: u8 = 20;
pub const MAT_TRACE_CARD: u8 = 21;
pub const MAT_TRACE_LOCKER: u8 = 22;

/// Slots the shift board has, and the pegs that are in them: a bottom row that never signed. The
/// numbers are the record, so they are here where a test and the level both read them.
pub const SHIFT_SLOTS: u32 = 12;
pub const SHIFT_PEGS: u32 = 8;
/// Slots in the card rack, and the cards punched. The two counts disagree on purpose, `:1389`.
pub const PUNCH_SLOTS: u32 = 5;
pub const PUNCH_CARDS: u32 = 4;
/// Lockers in the bank, and how many are left open.
pub const LOCKERS: u32 = 3;
pub const LOCKERS_OPEN: u32 = 1;
/// Where the open locker's leaf hangs, so a test can stand at it and find the door it belongs to.
pub const LOCKER_DOOR: [f32; 3] = [4.45, 0.65, 9.6];
/// A tin under the porter's bunk: `:1391` optional discovery. It is inside the bunk's footprint and
/// below the frame, so it is found by going in and looking down, not by standing at the door.
pub const HIDDEN_TIN: [f32; 3] = [-8.05, 0.10, 5.35];
/// The bunk the tin lies under, so a test can state that the tin is under it and not beside it.
pub const PORTER_BUNK: ([f32; 3], [f32; 3]) = ([-8.6, 0.0, 4.9], [-7.6, 0.5, 6.5]);
/// The card in that tin: the fifth punch card, in the porter's room and not in the rack.
pub const PORTER_CARD: ([f32; 3], [f32; 3]) = ([-8.15, 0.02, 5.25], [-7.95, 0.16, 5.45]);
/// The rack's free slot, where the card goes when the civilian carries it out.
pub const RACK_FREE: [f32; 3] = [4.53, 1.70, 8.10];
/// How near the civilian must be to the tin, and low, to reach the card.
pub const FIND_REACH: f32 = 1.4;

/// What the same room says, before and after a later discovery. `:1399`.
///
/// The room does not change when the card is carried out: the board keeps eight pegs and the rack
/// keeps its cards. What changes is what the two records mean together, so the reading is part of
/// the world's state and a test can read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// The board's empty row has no explanation: two rows signed, four cards punched.
    Unresolved,
    /// The fifth card was in the porter's room. The empty row is a card that was taken away.
    CardTaken,
}

/// The floor of each personal space, in the order of the machines: the porter's alcove off the
/// intake hall, the fitter's off the pump house, the sweeper's off the foundry. The regions are
/// written here so a test reads the room the level built instead of guessing at it.
pub const PERSONAL_SPACES: [([f32; 3], [f32; 3]); 3] = [
    ([-8.9, 0.0, 4.7], [-5.1, 2.7, 6.7]),
    ([-15.9, 0.0, -18.3], [-12.1, 2.7, -14.1]),
    ([35.1, 0.0, -3.9], [38.9, 2.5, -0.1]),
];

/// Kept: the door's slide rate is this world's, not the movement's.
pub const DOOR_SPEED: f32 = 1.7;
/// How far the eye may be from a door's centre and still reach it, in metres.
pub const REACH: f32 = 1.9;

/// Radians of camera turn per unit of pointer motion, and where the pitch stops: both live in
/// `core/src/camera.rs` now, which is the family's camera. Re-exported here because the HUD and the
/// tests name them from this module.
pub use crate::camera::{LOOK_RAD_PER_MOTION_UNIT, MAX_PITCH_RAD};

/// The facility's far plane, in metres: the page's own lens (`src/main.ts` builds a 220 m far
/// plane), stated once so the ported camera and the page agree.
pub const FAR_M: f64 = 220.0;

#[derive(Clone, Copy, Debug)]
pub struct Brush {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub kind: u8,
    pub id: u32,
    pub mat: u8,
}

impl Brush {
    pub fn new(min: [f32; 3], max: [f32; 3], kind: u8, id: u32, mat: u8) -> Self {
        Self { min, max, kind, id, mat }
    }
}

/// A lamp state. `civilians_game_contract.md:1335` asks that a lighting change "can be
/// observed and persisted", so a lamp is a thing with a switch and not a fixed brush: the
/// civilian reaches it, changes it, sees the difference and finds it again after a reload.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    /// The brush index the light is drawn at.
    pub brush: usize,
    pub on: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Door {
    pub id: u32,
    pub brush: usize,
    pub open: f32,
    pub target: f32,
}

#[derive(Clone, Debug)]
pub struct World {
    pub brushes: Vec<Brush>,
    pub doors: Vec<Door>,
    /// The body, its velocity and its 20 Hz accumulator: `motion::Player`.
    pub body: motion::Player,
    /// Where the civilian looks, in radians. The body's own motion never reads
    /// this; it is passed to the movement as the frame the wish is expressed in.
    pub camera: crate::camera::Camera,
    /// The pose key: held while the crouch key is down, and held past release
    /// while a standing body would not fit where it is.
    pub crouched: bool,
    /// Whether the body is on a ladder this frame — the world's answer to the
    /// same question the movement asks, kept for the HUD.
    pub climbing: bool,
    /// Index of the door in reach, or -1.
    pub near_door: i32,
    /// Index of the lamp in reach, or -1.
    pub near_lamp: i32,
    /// Every lamp in the facility, with its switch.
    pub lamps: Vec<Lamp>,
    /// The facility's machines: identities, roles and the routes their work takes them on.
    /// `civilians_game_contract.md:1356`.
    pub machines: Machines,
    /// World time, in seconds: the clock the machines' routines run on. `:1373`.
    pub time: f64,
    /// The fifth punch card has been carried out of the tin under the bunk. `:1399`, `:1391`.
    pub found_card: bool,
    /// The entity that comes looking. `:1404`.
    pub entity: crate::threat::Entity,
    /// The civilian is caught: the entity is at arm's length and saw the body a moment ago. It is a
    /// state the page reads, not a game-over; `:1601` leaves the consequence of a capture open.
    /// `:1471` threat balance.
    pub caught: bool,
    /// The hiding places and what has been looked into. `:481`-`:498`.
    pub hiding: crate::hiding::Hiding,
    /// The last door that shut: where it was and when. A shut door is a noise. `:488`.
    pub bang: Option<([f64; 3], f64)>,
    /// What the civilian has found, and in what order. Phase 6, `:1428`.
    pub story: crate::story::Story,
    pub pack: Vec<f32>,
}

impl Default for World {
    fn default() -> Self {
        World {
            brushes: Vec::new(),
            doors: Vec::new(),
            body: motion::Player::new([0.0; 3]),
            camera: crate::camera::Camera::standard([0.0, 0.0, 0.0], FAR_M),
            crouched: false,
            climbing: false,
            near_door: -1,
            near_lamp: -1,
            lamps: Vec::new(),
            machines: Machines::default(),
            time: 0.0,
            found_card: false,
            entity: crate::threat::Entity::default(),
            caught: false,
            hiding: crate::hiding::Hiding::default(),
            bang: None,
            story: crate::story::Story::default(),
            pack: Vec::new(),
        }
    }
}

fn circle_overlap_xz(mn: &[f32; 3], mx: &[f32; 3], x: f32, z: f32) -> bool {
    let cx = x.clamp(mn[0], mx[0]);
    let cz = z.clamp(mn[2], mx[2]);
    let dx = x - cx;
    let dz = z - cz;
    let r = motion::BODY_RADIUS as f32;
    dx * dx + dz * dz < r * r
}

fn box_overlap(alo: [f32; 3], ahi: [f32; 3], blo: [f32; 3], bhi: [f32; 3]) -> bool {
    alo[0] < bhi[0]
        && ahi[0] > blo[0]
        && alo[1] < bhi[1]
        && ahi[1] > blo[1]
        && alo[2] < bhi[2]
        && ahi[2] > blo[2]
}

/// Segment against a box, slab method, endpoints excluded.
fn segment_hits_box(a: [f32; 3], b: [f32; 3], mn: [f32; 3], mx: [f32; 3]) -> bool {
    let mut tmin: f32 = 0.0;
    let mut tmax: f32 = 1.0;
    for k in 0..3 {
        let d = b[k] - a[k];
        if d.abs() < 1e-6 {
            if a[k] < mn[k] || a[k] > mx[k] {
                return false;
            }
            continue;
        }
        let mut t1 = (mn[k] - a[k]) / d;
        let mut t2 = (mx[k] - a[k]) / d;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
        }
        tmin = tmin.max(t1);
        tmax = tmax.min(t2);
        if tmin > tmax {
            return false;
        }
    }
    tmax > 0.001 && tmin < 0.999
}

impl World {
    pub fn collider(&self, i: usize) -> Option<([f32; 3], [f32; 3])> {
        let b = self.brushes.get(i)?;
        match b.kind {
            KIND_SOLID => Some((b.min, b.max)),
            KIND_DOOR => {
                let door = self.doors.iter().find(|d| d.brush == i)?;
                let closed = (1.0 - door.open).clamp(0.0, 1.0);
                if closed <= 0.02 {
                    return None;
                }
                let mn = b.min;
                let mut mx = b.max;
                let len_x = b.max[0] - b.min[0];
                let len_z = b.max[2] - b.min[2];
                if len_x >= len_z {
                    mx[0] = mn[0] + len_x * closed;
                } else {
                    mx[2] = mn[2] + len_z * closed;
                }
                Some((mn, mx))
            }
            _ => None,
        }
    }

    /// The body's collider height for the current pose.
    pub fn height(&self) -> f64 {
        motion::height_for(self.crouched)
    }

    /// The eye at the last step, in world metres.
    pub fn eye(&self) -> [f64; 3] {
        self.body.eye()
    }

    /// The eye to draw: between the two most recent steps, so the visible body
    /// moves on the wall clock instead of in 20 Hz jumps.
    pub fn drawn_eye(&self) -> [f64; 3] {
        self.body.interpolated_eye()
    }

    /// Whether a standing body fits where the body is.
    ///
    /// The contract's ducts (`:236`) are the reason this exists: the crouch key
    /// must not raise the body into a duct's ceiling the moment it is released.
    fn can_stand(&self) -> bool {
        motion::clear(self, self.body.motion.feet, motion::BODY_HEIGHT)
    }

    fn ladder_at(&self, pos: [f32; 3]) -> Option<Brush> {
        for b in &self.brushes {
            if b.kind != KIND_LADDER {
                continue;
            }
            let inside = pos[0] > b.min[0] - 0.05
                && pos[0] < b.max[0] + 0.05
                && pos[2] > b.min[2] - 0.05
                && pos[2] < b.max[2] + 0.05;
            if inside && pos[1] >= b.min[1] - 0.1 && pos[1] <= b.max[1] + 0.01 {
                return Some(*b);
            }
        }
        None
    }

    pub fn step(&mut self, dt: f32, fwd: f32, strafe: f32, jump: bool, crouch: bool) {
        // The family banks the frame delta up to `motion::MAX_DT` and spends it in whole
        // steps. Clamping to 50 ms here was an assumption, and it threw away the rest of a
        // slow frame, so the walk lost time exactly when the machine was busy.
        let dt = dt.clamp(0.0, crate::motion::MAX_DT as f32);

        // Doors move before collision, so a door that is opening frees the gap. The
        // frame's own clamped delta drives them: a door that slides with the frame
        // rate would open faster on a fast machine than the body can walk through.
        for d in &mut self.doors {
            let delta = (d.target - d.open).clamp(-DOOR_SPEED * dt, DOOR_SPEED * dt);
            d.open = (d.open + delta).clamp(0.0, 1.0);
        }

        if crouch {
            self.crouched = true;
        } else if self.crouched && self.can_stand() {
            self.crouched = false;
        }

        let feet = self.body.motion.feet;
        self.climbing = self
            .ladder_at([feet[0] as f32, feet[1] as f32, feet[2] as f32])
            .is_some();

        // **No sign is changed here.** A key's `+1` forward is the camera's forward, because the
        // page's camera and this wish take both their axes from `motion::camera_basis`, through
        // `civ_camera_basis`. The negation that used to stand here was a second opinion about
        // which way the camera looks: A and D were fixed against it, then W and S went backwards
        // against the page. One basis, taken once.
        let wish = motion::Wish {
            forward: fwd as f64,
            strafe: strafe as f64,
            sneak: self.crouched,
            // The ABI has no sprint key: the civilian walks.
            sprint: false,
            jump,
        };
        // The body is copied out so the movement can read the world while it
        // moves; `motion::Player` is `Copy` and is put back below.
        let mut body = self.body;
        body.advance(&wish, self.camera.yaw_rad, dt as f64, self);
        self.body = body;

        // The machines move in the same step, against the same geometry, so a closed door holds
        // them too. They are copied out because the tick reads the world while it moves them.
        let mut machines = std::mem::take(&mut self.machines);
        machines.tick(self, dt as f64);
        self.machines = machines;
        // The entity moves on the same clock and the same geometry: it is copied out because its
        // tick reads the world while it walks. `:1418`, `:1419`.
        let mut entity = std::mem::take(&mut self.entity);
        let civilian = [self.body.motion.feet[0], self.body.motion.feet[1], self.body.motion.feet[2]];
        entity.tick(self, civilian, dt as f64);
        // A body this heavy turns a shut door it pushes: it stands at the leaf and moves into it.
        // `:1420` its body acts on an opening, and `:1422` a place it cannot walk to is not a place
        // it can search. The door still opens at its own speed, so the body waits for it.
        if entity.moving {
            for i in 0..self.doors.len() {
                if self.doors[i].target > 0.5 {
                    continue;
                }
                let b = self.brushes[self.doors[i].brush];
                let f = entity.feet;
                let dx = (b.min[0].max(f[0] as f32).min(b.max[0]) - f[0] as f32) as f64;
                let dz = (b.min[2].max(f[2] as f32).min(b.max[2]) - f[2] as f32) as f64;
                if (dx * dx + dz * dz).sqrt() < 1.1 {
                    self.doors[i].target = 1.0;
                }
            }
        }
        self.entity = entity;
        // The catch: at arm's length of a body it saw a moment ago. A sighting that the light has
        // taken away lasts `SIGHT_MEMORY`, so the end of a chase is a catch and a step in the dark
        // is not. `:1471` threat balance.
        let feet = self.body.motion.feet;
        self.caught = self.entity.reaches(feet)
            && self.entity.since_seen < crate::threat::SIGHT_MEMORY;
        // A helper that walks within arm's length of a hiding place has looked into it, and what it
        // found stays found for the body that cannot reach it. `:1424`.
        let places: Vec<[f64; 3]> = self.machines.list.iter().map(|m| m.feet).collect();
        self.hiding.sweep(&places);
        self.time += dt as f64;

        self.near_door = self.find_near_door();
        self.near_lamp = self.find_near_lamp();
    }

    /// Whether a body at this place stands in a lamp's light. The light is the **nearest** lamp
    /// within `threat::LIT_REACH`: the fixture the body is under. If that lamp is off, the body is
    /// in the dark for the eyes that look along the sight line, even when a farther lamp down the
    /// room is still on. This is the light the player can take away with one switch, and the switch
    /// is `:334`'s light made physical; `:338` puts both bodies at the same lights. The renderer
    /// draws the falloff; this is the game's reading of the fixture the body stands under. `:1471`.
    pub fn lit(&self, at: [f64; 3]) -> bool {
        let mut nearest: Option<(&Lamp, f64)> = None;
        for lamp in &self.lamps {
            let b = self.brushes[lamp.brush];
            let cx = ((b.min[0] + b.max[0]) * 0.5) as f64;
            let cz = ((b.min[2] + b.max[2]) * 0.5) as f64;
            let dx = cx - at[0];
            let dz = cz - at[2];
            let d2 = dx * dx + dz * dz;
            if d2 < crate::threat::LIT_REACH * crate::threat::LIT_REACH
                && nearest.map(|(_, best)| d2 < best).unwrap_or(true)
            {
                nearest = Some((lamp, d2));
            }
        }
        match nearest {
            Some((lamp, _)) => lamp.on,
            None => false,
        }
    }

    /// The lamp within reach of the eye, or -1. Same reach and same rule as a door: the
    /// civilian changes what they are standing at, not what they can see across the room.
    fn find_near_lamp(&self) -> i32 {
        let eye = self.eye();
        let mut best = -1i32;
        let mut best_d = REACH as f64;
        for (i, lamp) in self.lamps.iter().enumerate() {
            let b = self.brushes[lamp.brush];
            let cx = ((b.min[0] + b.max[0]) * 0.5) as f64;
            let cy = ((b.min[1] + b.max[1]) * 0.5) as f64;
            let cz = ((b.min[2] + b.max[2]) * 0.5) as f64;
            let (dx, dy, dz) = (cx - eye[0], cy - eye[1], cz - eye[2]);
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            if dist < best_d {
                best_d = dist;
                best = i as i32;
            }
        }
        best
    }

    fn find_near_door(&self) -> i32 {
        let eye = self.eye();
        // The camera's forward, from the one basis and not a fourth copy of it.
        let [fx, fz] = crate::camera::basis_for_yaw(self.camera.yaw_rad).forward;
        let mut best = -1;
        let mut best_d = REACH as f64;
        for (i, d) in self.doors.iter().enumerate() {
            let b = self.brushes[d.brush];
            let cx = ((b.min[0] + b.max[0]) * 0.5) as f64;
            let cyy = ((b.min[1] + b.max[1]) * 0.5) as f64;
            let cz = ((b.min[2] + b.max[2]) * 0.5) as f64;
            let dx = cx - eye[0];
            let dy = cyy - eye[1];
            let dz = cz - eye[2];
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            if dist > best_d {
                continue;
            }
            let flat = (dx * dx + dz * dz).sqrt().max(0.001);
            if (dx / flat) * fx + (dz / flat) * fz < 0.35 {
                continue;
            }
            best_d = dist;
            best = i as i32;
        }
        best
    }

    /// Reach for whatever is at the civilian's feet. A discovery is found by standing at it, and
    /// the low ones need a low body. `:1435` discoveries are places, `:1436` the order is the
    /// civilian's own.
    pub fn discover_at(&mut self) -> Option<usize> {
        let feet = self.body.motion.feet;
        for (i, d) in crate::story::DISCOVERIES.iter().enumerate() {
            if self.story.has(d.id) {
                continue;
            }
            if d.low && !self.crouched {
                continue;
            }
            let dx = feet[0] - d.at[0];
            let dz = feet[2] - d.at[2];
            if (dx * dx + dz * dz).sqrt() > d.reach {
                continue;
            }
            self.story.find(d.id);
            // The card under the bunk is the one that changes what the room means and what the
            // porter does, so it keeps its own consequences. `:1399`, `:1401`.
            if d.id == "card" {
                self.found_card = true;
                self.after_discovery();
            }
            return Some(i);
        }
        None
    }

    /// How many times a machine has stopped to look at a machine it knows. `:1375`, `:1470`.
    pub fn greetings(&self) -> u32 {
        self.machines.list.iter().map(|m| m.greetings).sum()
    }

    /// What the world's state amounts to at the end: what was found, in how many districts, and
    /// who knows whom. It resolves nothing. `:1440`-`:1443`.
    pub fn ending(&self) -> crate::story::Ending {
        let relationships = self
            .machines
            .list
            .iter()
            .map(|m| m.knows.iter().filter(|(_, a)| *a > 0).count())
            .sum();
        crate::story::Ending::of(&self.story, relationships)
    }

    /// The hiding place the civilian is in, if any. A place holds a body only if the body fits
    /// under its clearance, so entering one is a posture and not a label. `:483`, `:490`.
    pub fn hide_spot(&self) -> Option<usize> {
        let feet = self.body.motion.feet;
        // A crouched body is lower; `World::crouched` is the pose the civilian is holding.
        let body = if self.crouched { 1.0 } else { 1.8 };
        crate::hiding::SPOTS.iter().position(|s| s.holds(feet, body))
    }

    /// The loudest thing in the world right now, and where it is. `:488` noise is one of the
    /// detection factors, and this is what a body with ears can hear: a footstep, a machine
    /// working, a door that just shut.
    pub fn noise(&self) -> Option<crate::threat::Noise> {
        let mut loudest: Option<crate::threat::Noise> = None;
        let mut offer = |at: [f64; 3], loudness: f64, news: bool| {
            if loudest.map(|n| loudness > n.loudness).unwrap_or(true) {
                loudest = Some(crate::threat::Noise { at, loudness, news });
            }
        };
        // A footstep: a crouched walk is quiet, a walk is not, and a body that is still makes no
        // sound at all.
        if self.moving() {
            let feet = self.body.motion.feet;
            offer(feet, if self.crouched { 0.12 } else { 0.4 }, true);
        }
        // A machine working: it hums while it walks and is quiet while it waits. It is quieter than
        // a footstep, so it is heard only when it is close: measured 2026-12-10, a hum at 0.25 was
        // heard across the hall and the entity followed the machines instead of the civilian.
        for m in &self.machines.list {
            if m.wait <= 0.0 {
                offer(m.feet, 0.18, false);
            }
        }
        // The entity's own movement: a heavy body on a floor is a sound the player hears and the
        // entity itself does not (`Entity::hear_at` ignores a sound at its own feet). `:402` the
        // entity's sound reflects its physical capabilities.
        if self.entity.moving {
            offer(self.entity.feet, 0.3, true);
        }
        // A door that shut within the last second and a half.
        if let Some((at, when)) = self.bang {
            if self.time - when < 1.5 {
                offer(at, 0.85, true);
            }
        }
        loudest
    }

    /// The civilian's own footstep, and nothing else: what a test needs to separate a quiet walk
    /// from a loud one while machines hum in the same room. `:488`.
    pub fn footstep(&self) -> Option<crate::threat::Noise> {
        if !self.moving() {
            return None;
        }
        Some(crate::threat::Noise {
            at: self.body.motion.feet,
            loudness: if self.crouched { 0.12 } else { 0.4 },
            news: true,
        })
    }

    /// A helper is in the place with the civilian: it is in the way and it is noisy. `:1424`.
    pub fn helper_near(&self) -> bool {
        let feet = self.body.motion.feet;
        self.machines.list.iter().any(|m| {
            let dx = m.feet[0] - feet[0];
            let dz = m.feet[2] - feet[2];
            (dx * dx + dz * dz).sqrt() < 1.0
        })
    }

    /// The civilian is moving, which is one of the things that gives a body away. `:489`.
    pub fn moving(&self) -> bool {
        let v = self.body.motion.velocity;
        (v[0] * v[0] + v[2] * v[2]).sqrt() > 0.15
    }

    /// What the room says now. `:1399` a later discovery can put a new reading on a place that was
    /// read one way before: the card in the porter's tin turns an unexplained empty row into a card
    /// that somebody carried out. The pegs and the cards are unchanged; the meaning is not.
    pub fn reading(&self) -> Reading {
        if self.found_card {
            Reading::CardTaken
        } else {
            Reading::Unresolved
        }
    }

    /// Carry the card out of the tin and put it in the rack's free slot, and let the machines see
    /// it: the porter's route changes, `:1401`. This is idempotent, so a load can call it.
    pub fn after_discovery(&mut self) {
        if !self.found_card {
            return;
        }
        let (lo, hi) = PORTER_CARD;
        for brush in &mut self.brushes {
            if brush.mat == MAT_TRACE_CARD
                && brush.min[0] >= lo[0] - 0.01
                && brush.max[0] <= hi[0] + 0.01
                && brush.min[2] >= lo[2] - 0.01
                && brush.max[2] <= hi[2] + 0.01
            {
                let size = [
                    brush.max[0] - brush.min[0],
                    brush.max[1] - brush.min[1],
                    brush.max[2] - brush.min[2],
                ];
                let center = [
                    (brush.min[0] + brush.max[0]) * 0.5,
                    (brush.min[1] + brush.max[1]) * 0.5,
                    (brush.min[2] + brush.max[2]) * 0.5,
                ];
                let target = [
                    RACK_FREE[0] - center[0],
                    RACK_FREE[1] - center[1],
                    RACK_FREE[2] - center[2],
                ];
                brush.min = [brush.min[0] + target[0], brush.min[1] + target[1], brush.min[2] + target[2]];
                brush.max = [brush.min[0] + size[0], brush.min[1] + size[1], brush.min[2] + size[2]];
                break;
            }
        }
        self.machines.notice_discovery();
        // The brush moved, so the drawn pack is rebuilt: measured 2026-12-10, a save that moved
        // the card left the page drawing it where it was.
        self.brush_pack();
    }

    pub fn interact(&mut self) -> i32 {
        // A discovery is reached by standing at it, and the low ones by standing at them low. This
        // is checked before a lamp, because the tin sits under a lamp: measured 2026-12-10, the
        // lamp in the alcove took the key press and the card was never reached.
        if let Some(i) = self.discover_at() {
            return if crate::story::DISCOVERIES[i].id == "card" {
                2000
            } else {
                3000 + i as i32
            };
        }
        // A lamp in reach is switched next. It is what the civilian is standing at, and the
        // change is what `:1335` asks to be observable.
        let lamp = self.near_lamp;
        if lamp >= 0 {
            if let Some(entry) = self.lamps.get_mut(lamp as usize) {
                entry.on = !entry.on;
                return 1000 + lamp;
            }
        }
        let i = self.near_door;
        if i < 0 {
            return -1;
        }
        let d = &mut self.doors[i as usize];
        d.target = if d.target > 0.5 { 0.0 } else { 1.0 };
        // A door that is being shut is a bang, and a bang is a noise with a place. `:488`.
        if d.target < 0.5 {
            let b = &self.brushes[d.brush];
            let at = [
                ((b.min[0] + b.max[0]) * 0.5) as f64,
                ((b.min[1] + b.max[1]) * 0.5) as f64,
                ((b.min[2] + b.max[2]) * 0.5) as f64,
            ];
            self.bang = Some((at, self.time));
        }
        i
    }

    /// The camera look, in the family terms: the yaw **accumulates without a wrap**
    /// (its `Camera` stores an unbounded yaw, `camera.rs:47`), the pitch is taken away
    /// from the pointer delta and clamped at `MAX_PITCH_RAD`, and the sensitivity is
    /// the family constant. Wrapping the yaw was this port in assumption, and it is
    /// what made a slow turn jump at the seam.
    pub fn look(&mut self, dx: f32, dy: f32) {
        self.camera.look(dx as f64, dy as f64);
    }

    /// The yaw the page and the save read, in radians.
    pub fn yaw(&self) -> f32 {
        self.camera.yaw_rad as f32
    }

    /// The pitch the page and the save read, in radians.
    pub fn pitch(&self) -> f32 {
        self.camera.pitch_rad as f32
    }

    /// A yaw set from outside: a still's pose, a probe's aim, a save that reloads a turn.
    pub fn set_yaw(&mut self, yaw: f32) {
        self.camera.yaw_rad = yaw as f64;
    }

    /// Let world time pass with nobody in the room. The machines work their routines on this
    /// clock, so leaving a district does not pause it. `civilians_game_contract.md:1373`.
    pub fn advance_unobserved(&mut self, seconds: f64) {
        let mut machines = std::mem::take(&mut self.machines);
        machines.unobserved(self, seconds);
        self.machines = machines;
        // The helpers keep sweeping while nobody is in the room, so a place they work is a place
        // they have looked into even when the civilian was not there to see it. `:1423`.
        let places: Vec<[f64; 3]> = self.machines.list.iter().map(|m| m.feet).collect();
        self.hiding.sweep(&places);
        self.time += seconds.max(0.0);
    }

    pub fn teleport(&mut self, x: f32, y: f32, z: f32, yaw: f32) {
        self.body = motion::Player::new([x as f64, y as f64, z as f64]);
        // A teleported body is not standing on anything it has tested: the first
        // step's collision decides that, so the flag starts false.
        self.body.motion.grounded = false;
        self.camera.yaw_rad = yaw as f64;
        self.camera.pitch_rad = 0.0;
        self.camera.position_m = [x as f64, y as f64, z as f64];
        self.climbing = false;
    }

    /// Packed brushes for the renderer: nine floats per brush.
    pub fn brush_pack(&mut self) {
        // The lamp list is derived from the brushes. It is rebuilt only when the count changes,
        // so a switch the civilian has thrown survives a pack refresh.
        let lit: Vec<usize> = self
            .brushes
            .iter()
            .enumerate()
            .filter(|(_, b)| b.kind == KIND_LAMP)
            .map(|(i, _)| i)
            .collect();
        if self.lamps.len() != lit.len() {
            self.lamps = lit.into_iter().map(|brush| Lamp { brush, on: true }).collect();
        }
        self.pack.clear();
        for b in &self.brushes {
            self.pack.extend_from_slice(&[
                b.min[0], b.min[1], b.min[2], b.max[0], b.max[1], b.max[2], b.kind as f32,
                b.id as f32, b.mat as f32,
            ]);
        }
    }

    pub fn solid_at(&self, x: f32, y: f32, z: f32) -> bool {
        for i in 0..self.brushes.len() {
            if let Some((mn, mx)) = self.collider(i) {
                if x > mn[0] && x < mx[0] && y > mn[1] && y < mx[1] && z > mn[2] && z < mx[2] {
                    return true;
                }
            }
        }
        false
    }

    pub fn sound_loss(&self, a: [f32; 3], b: [f32; 3]) -> f32 {
        let mut hits = 0u32;
        for i in 0..self.brushes.len() {
            if let Some((mn, mx)) = self.collider(i) {
                if segment_hits_box(a, b, mn, mx) {
                    hits += 1;
                }
            }
        }
        let d = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt();
        hits as f32 * 6.0 + d * 0.06
    }
}

/// The brush world, answering the movement's four questions.
///
/// Brush bounds are `f32` (they are authored and drawn as `f32`); the queries are
/// `f64`, so the comparison is widened at this seam and nowhere else.
impl motion::Collision for World {
    fn body_hits(&self, body: motion::Body) -> bool {
        for i in 0..self.brushes.len() {
            let Some((mn, mx)) = self.collider(i) else { continue };
            if !circle_overlap_xz(&mn, &mx, body.x as f32, body.z as f32) {
                continue;
            }
            if (mn[1] as f64) < body.y_hi && (mx[1] as f64) > body.y_lo {
                return true;
            }
        }
        false
    }

    fn floor_under(&self, x: f64, z: f64, from_y: f64) -> Option<f64> {
        let mut top = f64::NEG_INFINITY;
        for i in 0..self.brushes.len() {
            let Some((mn, mx)) = self.collider(i) else { continue };
            if !circle_overlap_xz(&mn, &mx, x as f32, z as f32) {
                continue;
            }
            let surface = mx[1] as f64;
            if surface <= from_y + 1e-6 && surface > top {
                top = surface;
            }
        }
        if top.is_finite() {
            Some(top)
        } else {
            None
        }
    }

    fn ceiling_over(&self, x: f64, z: f64, from_y: f64) -> Option<f64> {
        let mut lowest = f64::INFINITY;
        for i in 0..self.brushes.len() {
            let Some((mn, mx)) = self.collider(i) else { continue };
            if !circle_overlap_xz(&mn, &mx, x as f32, z as f32) {
                continue;
            }
            let underside = mn[1] as f64;
            if underside >= from_y - 1e-6 && underside < lowest {
                lowest = underside;
            }
        }
        if lowest.is_finite() {
            Some(lowest)
        } else {
            None
        }
    }

    fn ladder(&self, feet: [f64; 3]) -> Option<[f64; 2]> {
        self.ladder_at([feet[0] as f32, feet[1] as f32, feet[2] as f32])
            .map(|b| [b.min[1] as f64, b.max[1] as f64])
    }
}

/// A body's standing cylinder, for callers that want the raw overlap test.
pub fn body_at(x: f64, z: f64, y_lo: f64, y_hi: f64) -> motion::Body {
    motion::Body { x, z, y_lo, y_hi }
}

#[allow(dead_code)]
fn _box_overlap_is_used(a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3]) -> bool {
    box_overlap(a, b, c, d)
}

#[allow(dead_code)]
fn _body_at_is_used() -> motion::Body {
    body_at(0.0, 0.0, 0.0, motion::BODY_HEIGHT)
}
