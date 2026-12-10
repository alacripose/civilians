//! Machines: identities, roles, destinations and movement.
//!
//! `civilians_game_contract.md:1356` opens Phase 3 with machine identities, occupational roles,
//! independent routines, destinations and movement. This module is the first layer of that: a
//! machine is a body with a name, a job, a list of places its job takes it, and the same
//! collision every other body uses. It walks the world's own geometry; it does not glide on a
//! path that ignores walls, and a closed door stops it like it stops the civilian.
//!
//! # What this layer does not do
//!
//! It has no memory, no relationships and no conversation yet — those are the next layers of
//! the same stage, and claiming them here would be claiming a capability the tree lacks. The
//! duty is a route and a wait: a machine goes where its work is, stays there a while, and goes
//! on.

use crate::motion::{self, Collision};

/// A machine's body, in metres. Narrower than the civilian and a little shorter, so a machine
/// fits the corridors the facility was built with and not a space the civilian cannot use.
pub const MACHINE_RADIUS: f64 = 0.32;
pub const MACHINE_HEIGHT: f64 = 1.55;

/// The walking pace of a working machine, in m/s. Slower than the civilian's walk: a machine is
/// not in a hurry and the civilian is.
pub const MACHINE_SPEED: f64 = 1.05;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Carries things between the halls.
    Porter,
    /// Works on the pumps and the pipes.
    Fitter,
    /// Sweeps the floors of its district.
    Sweeper,
}

impl Role {
    pub fn name(self) -> &'static str {
        match self {
            Role::Porter => "porter",
            Role::Fitter => "fitter",
            Role::Sweeper => "sweeper",
        }
    }

    /// The drawn height and width ratio, so a role is readable in the blockout: a porter is a tall
    /// box with a load, a fitter is low and wide, a sweeper is small.
    pub fn stature(self) -> (f64, f64) {
        match self {
            Role::Porter => (1.55, 0.32),
            Role::Fitter => (1.20, 0.42),
            Role::Sweeper => (0.95, 0.30),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Machine {
    pub id: u32,
    pub name: &'static str,
    pub role: Role,
    /// The places its work takes it, in order. It walks them in a loop.
    pub stops: Vec<[f64; 3]>,
    /// The stop it is walking to.
    pub heading_for: usize,
    /// The body's feet, in world metres.
    pub feet: [f64; 3],
    /// Where it faces, in radians: the direction of its last step, so the drawn body turns.
    pub facing: f64,
    /// Seconds it stays at a stop before it moves on.
    pub dwell: f64,
    pub wait: f64,
}

impl Machine {
    pub fn new(
        id: u32,
        name: &'static str,
        role: Role,
        stops: Vec<[f64; 3]>,
        dwell: f64,
        wait: f64,
    ) -> Self {
        let feet = stops.first().copied().unwrap_or([0.0; 3]);
        let heading_for = if stops.len() > 1 { 1 } else { 0 };
        Self {
            id,
            name,
            role,
            stops,
            heading_for,
            feet,
            facing: 0.0,
            dwell,
            wait,
        }
    }

    pub fn destination(&self) -> [f64; 3] {
        self.stops
            .get(self.heading_for)
            .copied()
            .unwrap_or(self.feet)
    }
}

/// The facility's machines.
#[derive(Clone, Debug, Default)]
pub struct Machines {
    pub list: Vec<Machine>,
}

impl Machines {
    /// The three machines the blockout is furnished with: one per district, each with a role and
    /// the places that role takes it. `:1357` identities, `:1358` roles, `:1359` routines,
    /// `:1360` destinations.
    pub fn facility() -> Self {
        Self {
            list: vec![
                Machine::new(
                    0,
                    "Vesna",
                    Role::Porter,
                    vec![[0.0, 0.0, 8.6], [0.0, 0.0, 0.4], [-3.0, 0.0, -8.0]],
                    2.5,
                    0.0,
                ),
                Machine::new(
                    1,
                    "Oskar",
                    Role::Fitter,
                    vec![[-13.0, 0.0, -7.0], [-21.0, 0.0, -11.0], [-11.0, 0.0, -12.0]],
                    3.0,
                    0.0,
                ),
                Machine::new(
                    2,
                    "Tamsin",
                    Role::Sweeper,
                    vec![[15.0, 0.0, -8.0], [24.0, 0.0, -8.0], [36.0, 0.0, -6.0]],
                    2.0,
                    0.0,
                ),
            ],
        }
    }

    /// Advance every machine by one frame. The same step the civilian's body takes, against the
    /// same geometry: a machine that meets a closed door waits, and it does not pass through a
    /// wall to keep its timetable.
    pub fn tick(&mut self, world: &crate::world::World, dt: f64) {
        for machine in &mut self.list {
            if machine.wait > 0.0 {
                machine.wait = (machine.wait - dt).max(0.0);
                continue;
            }
            let target = machine.destination();
            let (dx, dz) = (target[0] - machine.feet[0], target[2] - machine.feet[2]);
            let distance = (dx * dx + dz * dz).sqrt();
            if distance < 0.25 {
                // At the stop: stay for the dwell, then take the next one.
                machine.wait = machine.dwell;
                machine.heading_for = (machine.heading_for + 1) % machine.stops.len().max(1);
                continue;
            }
            let step = (MACHINE_SPEED * dt).min(distance);
            let (ux, uz) = (dx / distance, dz / distance);
            let (height, _width) = machine.role.stature();
            let candidate = [machine.feet[0] + ux * step, machine.feet[1], machine.feet[2] + uz * step];
            let next = if motion::clear(world, candidate, height) {
                candidate
            } else {
                // Slide along one axis: a machine that meets a corner goes round it, and a
                // machine that meets a flat wall waits instead of pushing through it.
                let along_x = [machine.feet[0] + ux * step, machine.feet[1], machine.feet[2]];
                let along_z = [machine.feet[0], machine.feet[1], machine.feet[2] + uz * step];
                if motion::clear(world, along_x, height) {
                    along_x
                } else if motion::clear(world, along_z, height) {
                    along_z
                } else {
                    machine.feet
                }
            };
            if next != machine.feet {
                machine.facing = uz.atan2(ux);
            }
            machine.feet = next;
            if let Some(floor) = world.floor_under(next[0], next[2], next[1] + 0.6) {
                if (floor - next[1]).abs() <= 0.6 {
                    machine.feet[1] = floor;
                }
            }
        }
    }

    /// The drawn bodies: nine floats per machine — centre, half size, role, id, facing — so the
    /// page draws what the core simulates and nothing of its own.
    pub fn pack(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.list.len() * 9);
        for machine in &self.list {
            let (height, width) = machine.role.stature();
            let half = (width * 0.5) as f32;
            out.extend_from_slice(&[
                machine.feet[0] as f32,
                (machine.feet[1] + height * 0.5) as f32,
                machine.feet[2] as f32,
                half,
                (height * 0.5) as f32,
                half,
                machine.role as u32 as f32,
                machine.id as f32,
                machine.facing as f32,
            ]);
        }
        out
    }
}
