//! The entity that comes looking, and the rules it is held to. `:1404`
//!
//! Phase 5 asks for a threat whose behavior stays inside its body and its senses: it walks the
//! same collision world the civilian walks, it cannot pass a gap narrower than its own reach, and
//! it looks for the place the civilian was last seen at, not for the place the civilian is now.
//! This module is that body and no more: pursuit comes in a later stage.

use crate::motion;
use crate::motion::Collision;
use crate::world::World;

/// How tall the entity stands. Taller than the civilian's body, so a duct the civilian crouches
/// into is not a duct the entity walks into. `:1420`.
pub const ENTITY_HEIGHT: f64 = 1.95;
/// How tall it is when it has folded its body to go through a low opening. `:1420` the body is
/// articulated, so an opening the standing body is refused is a way through for it and not a wall.
pub const ENTITY_LOW: f64 = 0.82;
/// The lowest clear height a folded body goes through. Below this it is a wall for everyone.
pub const ENTITY_CLEARANCE: f64 = 0.85;
/// How far it sees down an open sight line. `:1426`.
pub const SIGHT: f64 = 9.0;
/// The half-angle of what it sees in front of itself: it does not see behind its own head.
pub const SIGHT_CONE: f64 = 1.05;
/// Its walk. Slower than the civilian's 4.317 m/s, so being seen is not the end of the game.
pub const ENTITY_SPEED: f64 = 1.15;
/// How near its body has to be for the civilian to be caught: the reach of an arm. `:1471` threat
/// balance, and the page draws the frame the player is in when it happens.
pub const CATCH: f64 = 0.9;
/// How long a sighting lasts after the body that made it has lost the light. A body it saw a
/// moment ago is still a body it can reach, so a catch is the end of a chase and not a step in the
/// dark. `:1471`.
pub const SIGHT_MEMORY: f64 = 1.5;
/// The radius within which the **nearest** lamp is the light a body stands in. If that lamp is off,
/// the body is in the dark for these eyes even when a farther lamp down the room is on: the switch
/// at the fixture the body is under is the light the player can take away. The lamp itself throws
/// farther, so a pool is a place, not a point. `:334` the lights are physical, `:338` both the
/// civilian and a threat work them.
pub const LIT_REACH: f64 = 7.0;
/// How near a stop counts as reached.
pub const ARRIVE: f64 = 0.35;
/// The quietest thing it can hear, after the distance has taken its share. `:488`.
pub const HEAR: f64 = 0.12;
/// How fast a sound falls off with distance: at 4 m it is half as loud.
pub const HEAR_FALLOFF: f64 = 4.0;

/// A sound in the world: how loud it is at its own place, and where that place is. `:488`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Noise {
    pub at: [f64; 3],
    pub loudness: f64,
    /// Whether the sound is news: a footstep and a shut door are, a machine that is always working
    /// is not. A body hears both and only goes to the news. `:488`.
    pub news: bool,
}

/// The body that comes looking. `:1418` it moves through geometry on valid routes, `:1419` it
/// never teleports, `:1422` it searches where it last saw the civilian.
#[derive(Clone, Debug)]
pub struct Entity {
    /// Feet, at the floor.
    pub feet: [f64; 3],
    /// Where it faces, radians.
    pub facing: f64,
    /// The place it is walking to. Only ever a place it saw or a place of its own.
    pub target: [f64; 3],
    /// The last place the civilian was seen at. `None` until it has seen the civilian once.
    pub last_known: Option<[f64; 3]>,
    /// Everything it has done, for a test to read: each entry is where its feet were, in order.
    pub walked: Vec<[f64; 3]>,
    /// How many times it has looked at a place and found nobody.
    pub looked: u32,
    /// How tall it is standing, which is the body it must fit. `:1420` a body that can go low.
    pub height: f64,
    /// Its body is folded, so it is inside an opening only a folded body fits. `:1420`.
    pub folded: bool,
    /// Whether it can fold at all. A body that cannot is refused by the same opening, which is
    /// what `:1420` means by an articulated body: the way through depends on the body.
    pub duck: bool,
    /// How often the civilian has been seen in each hiding place: what it has learned of the
    /// civilian's habits. `:1421` behavior responds to civilian habits.
    pub habit: [u32; crate::hiding::SPOTS.len()],
    /// The places it has searched, in the order it searched them. `:1425` observable.
    pub searched: Vec<usize>,
    /// The places it is going to next, newest first: a helper's finding, or a noise. `:1424`,
    /// `:488`.
    pub errands: Vec<[f64; 3]>,
    /// The places a helper has already told it about, so one finding is one stop.
    pub known: [bool; crate::hiding::SPOTS.len()],
    /// Seconds it has spent pushing at a place without moving. `:1418` it uses routes that exist;
    /// a place behind a route that is shut is a place it gives up on instead of standing at for ever.
    pub stuck: f64,
    /// The places it could not reach, so the walk does not try them again in the same search.
    pub skipped: Vec<usize>,
    /// Seconds spent walking to the errand at the front of the list: a place it cannot reach in
    /// this time is given up on, so a shut route does not hold the whole search.
    pub errand_wait: f64,
    /// The last sound it heard, for a test to read. `:488`.
    pub heard: Option<Noise>,
    /// Whether it moved this tick: a heavy body on a floor is a sound the player hears and the
    /// entity does not. `:402`.
    pub moving: bool,
    /// It has reached the place it last saw the civilian and is sweeping the places it knows.
    /// `:1422` the last-known place comes first, `:1425` the sweep is a list of places and a walk.
    pub searching: bool,
    /// Whether it sees the civilian this tick. The page reads this, and a catch needs it: a body
    /// that was never seen cannot be caught, even when the two bodies touch. `:1471`.
    pub seeing: bool,
    /// Seconds since it last saw the civilian. A body it saw a moment ago is still a body it can
    /// reach; the memory is `SIGHT_MEMORY`. `:1471`.
    pub since_seen: f64,
}

impl Default for Entity {
    fn default() -> Self {
        Entity {
            feet: [0.0, 0.0, 8.6],
            facing: 0.0,
            target: [0.0, 0.0, 8.6],
            last_known: None,
            walked: Vec::new(),
            looked: 0,
            height: ENTITY_HEIGHT,
            folded: false,
            duck: true,
            habit: [0; crate::hiding::SPOTS.len()],
            searched: Vec::new(),
            errands: Vec::new(),
            known: [false; crate::hiding::SPOTS.len()],
            stuck: 0.0,
            skipped: Vec::new(),
            errand_wait: 0.0,
            heard: None,
            moving: false,
            searching: false,
            seeing: false,
            since_seen: 1.0e9,
        }
    }
}

impl Entity {
    /// Standing in the hall at `at`, looking east.
    pub fn new(at: [f64; 3]) -> Self {
        let mut e = Entity::default();
        e.feet = at;
        e.target = at;
        e
    }

    /// What the entity knows after looking. `:1422` a sight line is what gives it the civilian's
    /// place, so a civilian behind a wall is not known, and `:1426` nothing else tells it.
    /// Whether the entity is within reach of the civilian. It is a measurement of the chase and not
    /// a game-over: the contract leaves the consequence of a capture unresolved (`:1601` "Survival —
    /// Exact consequences of individual capture encounters"), so this is the risk made a number and
    /// no ending is invented from it. `:1471` threat balance.
    pub fn reaches(&self, civilian: [f64; 3]) -> bool {
        let dx = civilian[0] - self.feet[0];
        let dz = civilian[2] - self.feet[2];
        (dx * dx + dz * dz).sqrt() < CATCH
    }

    pub fn look(&mut self, world: &World, civilian: [f64; 3]) -> bool {
        let dx = civilian[0] - self.feet[0];
        let dz = civilian[2] - self.feet[2];
        let flat = (dx * dx + dz * dz).sqrt();
        let ahead = (dz.atan2(dx) - self.facing).rem_euclid(std::f64::consts::TAU);
        let ahead = ahead.min(std::f64::consts::TAU - ahead);
        let within = ahead < SIGHT_CONE;
        let near = flat < SIGHT;
        // **A body it cannot see in the light is a body it cannot see.** The lamp within `LIT_REACH`
        // of the civilian is the light the civilian is standing in; a switched lamp takes that body
        // out of the entity's eyes without moving either body. `:334`, `:338`, `:1471`.
        let lit = world.lit(civilian);
        // The sight line and the place the civilian is standing in: `hiding` holds both, so the
        // entity and a helper read the same place with the same rule and different bodies.
        // `:487`, `:492`, `:496`, `:498`.
        let seen = lit
            && near
            && within
            && crate::hiding::sees(
                world,
                self.feet,
                civilian,
                crate::hiding::Capability::StandsTall,
                world.moving(),
            );
        self.seeing = seen;
        if seen {
            self.since_seen = 0.0;
            self.last_known = Some(civilian);
            self.searching = false;
            self.target = civilian;
            // A place it has seen the civilian in is a place it will look at first next time.
            // `:1421` civilian habits. The place is read from the civilian's own feet, so a body
            // it saw in a place counts even when the world's body is somewhere else.
            if let Some(i) = crate::hiding::SPOTS
                .iter()
                .position(|s| s.holds(civilian, 1.0))
            {
                self.habit[i] = self.habit[i].saturating_add(1);
            }
        }
        seen
    }

    /// The order it searches places in: the places it has seen the civilian in most, then the
    /// nearest. `:1421` habits, `:1425` the order is a value a test can read.
    pub fn search_order(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..crate::hiding::SPOTS.len()).collect();
        order.sort_by(|a, b| {
            let habit = self.habit[*b].cmp(&self.habit[*a]);
            if habit != std::cmp::Ordering::Equal {
                return habit;
            }
            let da = {
                let s = &crate::hiding::SPOTS[*a];
                (s.at[0] - self.feet[0]).powi(2) + (s.at[2] - self.feet[2]).powi(2)
            };
            let db = {
                let s = &crate::hiding::SPOTS[*b];
                (s.at[0] - self.feet[0]).powi(2) + (s.at[2] - self.feet[2]).powi(2)
            };
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        });
        order
    }

    /// Search the next place it has not searched yet: walk to it, and when it is there, record
    /// that it was searched. `:1425` the search is a list of places and a walk, so two runs of the
    /// same world search the same places in the same order.
    pub fn search_step(&mut self, world: &World, dt: f64) -> Option<usize> {
        // A helper that found a place is news the body uses: an errand is looked at before the body
        // walks its own list. `:1424` helpers expose places, and the body goes to them.
        if let Some(next) = self.errands.first().copied() {
            if !self.line_clear(world, next) {
                // A place with a wall between it and the body is not a place it can search from
                // here: it drops the errand instead of pushing at the wall. `:1418`.
                self.errands.remove(0);
                self.errand_wait = 0.0;
                return None;
            }
            self.target = next;
            let dx = next[0] - self.feet[0];
            let dz = next[2] - self.feet[2];
            self.errand_wait += dt;
            if (dx * dx + dz * dz).sqrt() < ARRIVE.max(0.7)
                || self.stuck > 2.0
                || self.errand_wait > 6.0
            {
                self.errands.remove(0);
                self.stuck = 0.0;
                self.errand_wait = 0.0;
            } else {
                self.walk(world, dt);
            }
            return None;
        }
        // It searches around the place it last saw the civilian, not the whole complex: a body that
        // lost someone behind a wall looks where it lost them. `:1422` the last-known place is the
        // centre of the search, and `:1418` it walks there rather than across the map.
        const RADIUS: f64 = 8.0;
        let centre = self.last_known.unwrap_or(self.feet);
        let next = self
            .search_order()
            .into_iter()
            .find(|i| {
                let a = crate::hiding::SPOTS[*i].approach;
                let d = ((a[0] - centre[0]).powi(2) + (a[2] - centre[2]).powi(2)).sqrt();
                d < RADIUS && !self.searched.contains(i) && !self.skipped.contains(i)
            })?;
        let spot = &crate::hiding::SPOTS[next];
        // It walks to the approach, not to the middle of the place: a hiding place is small, and a
        // body that stands at its approach can look into it. `:1423` the narrow places are the
        // helpers' ground, and the body looks in from outside. A place is searched when the body
        // is within its own width of the approach, because a body cannot stand on a point:
        // measured 2026-12-10, a stop at the place's centre was never reached and never counted.
        self.target = spot.approach;
        let dx = spot.approach[0] - self.feet[0];
        let dz = spot.approach[2] - self.feet[2];
        if (dx * dx + dz * dz).sqrt() < ARRIVE.max(0.7) {
            self.searched.push(next);
            return Some(next);
        }
        if self.stuck > 2.0 || !self.line_clear(world, spot.approach) {
            // The route to this place is shut or a wall stands between: it gives up on it and goes
            // to the next one rather than standing at a wall for ever. `:1418` the routes it uses
            // are routes that exist.
            self.skipped.push(next);
            self.stuck = 0.0;
            return None;
        }
        self.walk(world, dt);
        None
    }

    /// Whether a straight walk from here to `to` stays in space this body fits. It is a straight
    /// line, not a route: a body with a wall between it and a place does not take a stop there.
    /// `:1418` the entity traverses geometry through physically valid routes.
    fn line_clear(&self, world: &World, to: [f64; 3]) -> bool {
        let here = self.feet;
        let d = ((to[0] - here[0]).powi(2) + (to[2] - here[2]).powi(2)).sqrt();
        // A wall leaf is 0.2 m thick, so the samples are closer together than that: a sample every
        // 0.3 m steps over a leaf and reports a wall as open.
        let steps = ((d / 0.12).ceil() as usize).max(1);
        for i in 1..=steps {
            let t = i as f64 / steps as f64;
            let p = [
                here[0] + (to[0] - here[0]) * t,
                0.0,
                here[2] + (to[2] - here[2]) * t,
            ];
            if !crate::motion::clear(world, p, self.height) {
                return false;
            }
        }
        true
    }

    /// It is in a maintenance space: folded, in a duct or a stub, where a standing body is
    /// refused. `:1423`, and the ventilation route of `:494`.
    pub fn in_vent(&self) -> bool {
        self.folded
    }

    /// Walk one step toward the target. The step is never longer than `ENTITY_SPEED * dt`, and a
    /// step into a wall is a step along the wall or no step at all: `:1418`, `:1419`. A step the
    /// standing body is refused, but a folded body clears, folds the body: `:1420`.
    pub fn walk(&mut self, world: &World, dt: f64) -> bool {
        // Stand up where there is room, before deciding how to move: a body that stayed folded
        // after the opening would be a body with no reason to be small.
        if self.folded && motion::clear(world, self.feet, ENTITY_HEIGHT) {
            self.folded = false;
            self.height = ENTITY_HEIGHT;
        }
        let (dx, dz) = (self.target[0] - self.feet[0], self.target[2] - self.feet[2]);
        let distance = (dx * dx + dz * dz).sqrt();
        if distance < ARRIVE {
            return true;
        }
        let step = (ENTITY_SPEED * dt).min(distance);
        let (ux, uz) = (dx / distance, dz / distance);
        self.facing = uz.atan2(ux);
        let candidate = [self.feet[0] + ux * step, self.feet[1], self.feet[2] + uz * step];
        let next = if motion::clear(world, candidate, self.height) {
            candidate
        } else if self.duck && motion::clear(world, candidate, ENTITY_LOW) {
            // The standing body is refused and the folded body clears: go through folded, and
            // stay folded until there is room to stand. `:1420`.
            self.folded = true;
            self.height = ENTITY_LOW;
            candidate
        } else if motion::clear(world, [candidate[0], self.feet[1], self.feet[2]], self.height) {
            [candidate[0], self.feet[1], self.feet[2]]
        } else if motion::clear(world, [self.feet[0], self.feet[1], candidate[2]], self.height) {
            [self.feet[0], self.feet[1], candidate[2]]
        } else {
            self.feet
        };
        if next != self.feet {
            self.walked.push(next);
            self.moving = true;
        }
        self.feet = next;
        if let Some(floor) = world.floor_under(next[0], next[2], next[1] + 0.6) {
            if (floor - next[1]).abs() <= 0.6 {
                self.feet[1] = floor;
            }
        }
        next == self.feet && distance < ARRIVE
    }

    /// What it can hear. `:488` a sound is a place, and a body that hears one goes there: it does
    /// not learn where the civilian is, only where the sound was.
    pub fn hear(&mut self, world: &World) -> Option<Noise> {
        let noise = world.noise()?;
        // A body does not hear itself. The world reports the entity's own movement at the entity's
        // own feet in the same tick, and that place is the one noise it must not answer: a body
        // that chased its own step would follow itself round the facility. `:402`, `:488`.
        if noise.at == world.entity.feet {
            return None;
        }
        self.hear_at(noise)
    }

    /// One sound, offered to the body. `:488` what it gets is a place to go, not the civilian's
    /// place: `last_known` stays the last place it *saw* the civilian, so a sound never turns into
    /// knowledge of where the civilian is now.
    pub fn hear_at(&mut self, noise: Noise) -> Option<Noise> {
        let dx = noise.at[0] - self.feet[0];
        let dz = noise.at[2] - self.feet[2];
        let distance = (dx * dx + dz * dz).sqrt();
        let heard = noise.loudness / (1.0 + distance / HEAR_FALLOFF);
        if heard <= HEAR {
            return None;
        }
        self.heard = Some(noise);
        // The sound is the newest thing it knows, so it goes to the front of what it is doing,
        // unless it is already going there or is standing in it.
        let near = distance < 0.5;
        let known = self
            .errands
            .iter()
            .any(|p| (p[0] - noise.at[0]).abs() < 0.5 && (p[2] - noise.at[2]).abs() < 0.5);
        if noise.news && !near && !known {
            self.errands.insert(0, noise.at);
            if self.errands.len() > 4 {
                self.errands.truncate(4);
            }
        }
        Some(noise)
    }

    /// A helper's finding becomes a stop on the entity's own route. `:1424` a helper exposes a
    /// hiding place, and the body that could not read it now goes there.
    pub fn notice_helpers(&mut self, world: &World) -> Vec<usize> {
        let mut found = Vec::new();
        for (i, searched) in world.hiding.searched.iter().enumerate() {
            if *searched && !self.known[i] {
                self.known[i] = true;
                // The errand is the approach of the place, not its middle: a body walks to where
                // it can look in, and the middle of a hiding place is where only a helper fits.
                // `:1423` narrow spaces are the helpers' ground.
                self.errands.push(crate::hiding::SPOTS[i].approach);
                found.push(i);
            }
        }
        found
    }

    /// One tick of the entity: look, take what the helpers found, listen, then walk. `:1422` what
    /// is not seen is not known, so the target stays at the last place it was seen, heard or told
    /// about even while the civilian moves away.
    pub fn tick(&mut self, world: &World, civilian: [f64; 3], dt: f64) {
        self.moving = false;
        self.since_seen += dt;
        let before = self.feet;
        let mut walked = false;
        let seen = self.look(world, civilian);
        self.notice_helpers(world);
        if !seen {
            self.hear(world);
            // The place it last saw the civilian is the strongest news it has, so it goes there
            // first; from there it sweeps the places it knows and the places a helper found.
            // `:1422` a last-known location, not the civilian's current one; `:1425` a search is a
            // list of places and a walk.
            if let Some(place) = self.last_known {
                if !self.searching {
                    self.target = place;
                    let dx = place[0] - self.feet[0];
                    let dz = place[2] - self.feet[2];
                    if (dx * dx + dz * dz).sqrt() < 0.5 || self.stuck > 4.0 {
                        // It is there, or the way there is shut: either way the search starts from
                        // where the body is. `:1418` a route that does not exist is not used.
                        self.searching = true;
                    } else {
                        self.walk(world, dt);
                        walked = true;
                    }
                } else {
                    self.search_step(world, dt);
                    walked = true;
                }
            } else if let Some(promise) = self.errands.first().copied() {
                self.target = promise;
                self.errand_wait += dt;
                let dx = promise[0] - self.feet[0];
                let dz = promise[2] - self.feet[2];
                if (dx * dx + dz * dz).sqrt() < ARRIVE || self.errand_wait > 6.0 {
                    self.errands.remove(0);
                    self.errand_wait = 0.0;
                    if let Some(after) = self.errands.first().copied() {
                        self.target = after;
                    }
                }
            }
        }
        if !walked {
            self.walk(world, dt);
        }
        let moved = ((self.feet[0] - before[0]).powi(2) + (self.feet[2] - before[2]).powi(2)).sqrt();
        if moved < 0.002 {
            self.stuck += dt;
        } else {
            self.stuck = 0.0;
        }
    }

    /// Whether an opening of this clear height is a way through for this body. `:1420` a duct is
    /// not a wall for everyone and not a door for everyone.
    pub fn fits(&self, clear: f64) -> bool {
        if clear >= ENTITY_HEIGHT {
            return true;
        }
        self.duck && clear >= ENTITY_CLEARANCE
    }
}
