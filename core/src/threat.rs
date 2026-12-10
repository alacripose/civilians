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
/// How far it sees down an open sight line. `:1426`.
pub const SIGHT: f64 = 9.0;
/// The half-angle of what it sees in front of itself: it does not see behind its own head.
pub const SIGHT_CONE: f64 = 1.05;
/// Its walk. Slower than the civilian's 4.317 m/s, so being seen is not the end of the game.
pub const ENTITY_SPEED: f64 = 1.15;
/// How near a stop counts as reached.
pub const ARRIVE: f64 = 0.35;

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
    pub fn look(&mut self, world: &World, civilian: [f64; 3]) -> bool {
        let dx = civilian[0] - self.feet[0];
        let dz = civilian[2] - self.feet[2];
        let flat = (dx * dx + dz * dz).sqrt();
        let ahead = (dz.atan2(dx) - self.facing).rem_euclid(std::f64::consts::TAU);
        let ahead = ahead.min(std::f64::consts::TAU - ahead);
        let within = ahead < SIGHT_CONE;
        let near = flat < SIGHT;
        // A thin probe down the sight line: the walls between the eye and the civilian are what
        // stops the look, and the entity has no other sense.
        let steps = 8.max((flat / 0.5) as usize);
        let mut open = true;
        for i in 1..steps {
            let t = i as f64 / steps as f64;
            let x = self.feet[0] + dx * t;
            let z = self.feet[2] + dz * t;
            let y = self.feet[1] + 0.6;
            if world.solid_at(x as f32, y as f32, z as f32) {
                open = false;
                break;
            }
        }
        let seen = near && within && open;
        if seen {
            self.last_known = Some(civilian);
            self.target = civilian;
        }
        seen
    }

    /// Walk one step toward the target. The step is never longer than `ENTITY_SPEED * dt`, and a
    /// step into a wall is a step along the wall or no step at all: `:1418`, `:1419`.
    pub fn walk(&mut self, world: &World, dt: f64) -> bool {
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
        } else if motion::clear(world, [candidate[0], self.feet[1], self.feet[2]], self.height) {
            [candidate[0], self.feet[1], self.feet[2]]
        } else if motion::clear(world, [self.feet[0], self.feet[1], candidate[2]], self.height) {
            [self.feet[0], self.feet[1], candidate[2]]
        } else {
            self.feet
        };
        if next != self.feet {
            self.walked.push(next);
        }
        self.feet = next;
        if let Some(floor) = world.floor_under(next[0], next[2], next[1] + 0.6) {
            if (floor - next[1]).abs() <= 0.6 {
                self.feet[1] = floor;
            }
        }
        next == self.feet && distance < ARRIVE
    }

    /// One tick of the entity: look, then walk. `:1422` what is not seen is not known, so the
    /// target stays at the last place it was seen even while the civilian moves away.
    pub fn tick(&mut self, world: &World, civilian: [f64; 3], dt: f64) {
        self.look(world, civilian);
        self.walk(world, dt);
    }
}
