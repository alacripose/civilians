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

/// A responsibility a machine keeps that its job does not cover. Keeping it costs the job time,
/// which is the conflict `:1377` names.
pub struct Personal {
    pub what: &'static str,
    pub place: [f64; 3],
    pub kept: u32,
}

impl Clone for Personal {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for Personal {}

impl std::fmt::Debug for Personal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Personal({} at {:?}, kept {})", self.what, self.place, self.kept)
    }
}

/// A routine a machine keeps after it has forgotten why. `:1378`.
pub struct Ritual {
    pub what: &'static str,
    pub place: [f64; 3],
    /// The reason, if any machine still knows it. A ritual whose reason is gone keeps going.
    pub reason: Option<&'static str>,
    pub kept: u32,
}

impl Clone for Ritual {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for Ritual {}

impl std::fmt::Debug for Ritual {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Ritual({} at {:?}, reason {:?}, kept {})",
            self.what, self.place, self.reason, self.kept
        )
    }
}

#[derive(Clone, Debug)]
pub struct Machine {
    /// The job it was given. `:1361`.
    pub duty: &'static str,
    /// The responsibility it keeps that the job does not cover, if it has one. `:1377`.
    pub personal: Option<Personal>,
    /// The routine it keeps after forgetting its reason, if it has one. `:1378`.
    pub ritual: Option<Ritual>,
    /// Seconds it loses to its personal responsibility on each loop: the cost of the conflict.
    pub personal_cost: f64,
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
    /// How many stops it has arrived at, and how far it has walked: the record a routine leaves
    /// when nobody is watching it, `:1373`.
    pub visited: u32,
    pub travel: f64,
    /// The places its work has taken it, remembered. Two machines that work the same place know
    /// each other, which is how a relationship starts here: `:1375`.
    pub met: Vec<[f64; 3]>,
    /// Who it knows, and how strongly: the other machine's id and an affinity.
    pub knows: Vec<(u32, i32)>,
    /// Times it has disagreed with another machine about the place they share, and carried on
    /// working, `:1376`.
    pub disagreements: u32,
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
        let duty = match role {
            Role::Porter => "carries loads between the halls",
            Role::Fitter => "keeps the pumps and the pipes running",
            Role::Sweeper => "sweeps the floors of its district",
        };
        Self {
            duty,
            personal: None,
            ritual: None,
            personal_cost: 2.0,
            id,
            name,
            role,
            stops,
            heading_for,
            feet,
            facing: 0.0,
            dwell,
            wait,
            visited: 0,
            travel: 0.0,
            met: Vec::new(),
            knows: Vec::new(),
            disagreements: 0,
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
    /// the places that role takes it. `:1360` identities, `:1361` roles, `:1362` routines,
    /// `:1363` destinations.
    pub fn facility() -> Self {
        let mut machines = Self {
            list: vec![
                Machine::new(
                    0,
                    "Vesna",
                    Role::Porter,
                    // Through the door on the straight line, then into the hall: a route that cuts
                    // a corner is a route the wall stops, measured 2026-12-10.
                    // A closed circuit: every leg, including the one back to the first stop, goes
                    // through a doorway and not through a wall.
                    vec![
                        [0.0, 0.0, 8.6],
                        // The stop the sweeper also works: the place where they know each other.
                        [0.0, 0.0, 6.5],
                        [0.0, 0.0, 2.0],
                        [0.0, 0.0, -5.0],
                        [-3.0, 0.0, -8.0],
                        [0.0, 0.0, -5.0],
                        [0.0, 0.0, 2.0],
                        [0.0, 0.0, 6.5],
                    ],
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
                    // Round the foundry stair, which is solid to the top step: a straight line from
                    // the door to the far wall walks into it.
                    // She sweeps the intake hall too, so the porter and the sweeper work one place
                    // and know each other: a relationship that comes from the work, `:1375`. Every
                    // leg below is a leg through a doorway, not a line through a wall.
                    vec![
                        [0.0, 0.0, 6.5],
                        [0.0, 0.0, 2.0],
                        [0.0, 0.0, -5.0],
                        [0.0, 0.0, -12.0],
                        [10.0, 0.0, -12.0],
                        [14.0, 0.0, -12.0],
                        [15.0, 0.0, -8.0],
                        [24.0, 0.0, -8.0],
                        [27.6, 0.0, -8.0],
                        [28.0, 0.0, -12.0],
                        [36.0, 0.0, -12.0],
                        // Back the same way, so the loop closes through the doors it came through.
                        [28.0, 0.0, -12.0],
                        [27.6, 0.0, -8.0],
                        [24.0, 0.0, -8.0],
                        [15.0, 0.0, -8.0],
                        [14.0, 0.0, -12.0],
                        [10.0, 0.0, -12.0],
                        [0.0, 0.0, -12.0],
                        [0.0, 0.0, -5.0],
                        [0.0, 0.0, 2.0],
                    ],
                    2.0,
                    0.0,
                ),
            ],
        };
        // Oskar keeps a valve he was never assigned: two seconds of his duty, every loop, at the
        // end of the pump hall. The responsibility is his and the job does not cover it, `:1377`.
        machines.list[1].personal = Some(Personal {
            what: "checks the valve nobody asked him to check",
            place: [-21.0, 0.0, -11.0],
            kept: 0,
        });
        // Tamsin sweeps the square at the intake door every loop. She has kept it long enough to
        // have lost the reason, and keeps it anyway, `:1378`.
        machines.list[2].ritual = Some(Ritual {
            what: "sweeps the same square by the intake door",
            place: [0.0, 0.0, 6.5],
            reason: None,
            kept: 0,
        });
        // Vesna is the mundane machine `:1379` names: a porter with a route, a load and no secret.
        // Her `personal` and `ritual` stay empty on purpose.
        machines
    }

    /// Advance every machine by one frame. The same step the civilian's body takes, against the
    /// same geometry: a machine that meets a closed door waits, and it does not pass through a
    /// wall to keep its timetable.
    pub fn tick(&mut self, world: &crate::world::World, dt: f64) {
        for machine in &mut self.list {
            // The rest of the loop is below; the block is kept flat so the borrow stays simple.
            if machine.wait > 0.0 {
                machine.wait = (machine.wait - dt).max(0.0);
                continue;
            }
            let target = machine.destination();
            let (dx, dz) = (target[0] - machine.feet[0], target[2] - machine.feet[2]);
            let distance = (dx * dx + dz * dz).sqrt();
            if distance < 0.25 {
                // At the stop: stay for the dwell, then take the next one. The place is
                // remembered once, so a route walked ten times is ten visits and one place.
                machine.visited += 1;
                let place = machine.destination();
                let known = machine
                    .met
                    .iter()
                    .any(|p| (p[0] - place[0]).abs() < 0.5 && (p[2] - place[2]).abs() < 0.5);
                if !known {
                    machine.met.push(place);
                }
                machine.wait = machine.dwell;
                let near = |place2: [f64; 3]| {
                    (place2[0] - place[0]).abs() < 0.6 && (place2[2] - place[2]).abs() < 0.6
                };
                // A responsibility the job does not cover, kept at a place the job passes. It is
                // time out of the duty, which is the conflict `:1377` asks for.
                if let Some(personal) = machine.personal {
                    if near(personal.place) {
                        if let Some(entry) = machine.personal.as_mut() {
                            entry.kept += 1;
                        }
                        machine.wait += machine.personal_cost;
                    }
                }
                // A routine kept after the reason for it was lost. `:1378`.
                if let Some(ritual) = machine.ritual {
                    if near(ritual.place) {
                        if let Some(entry) = machine.ritual.as_mut() {
                            entry.kept += 1;
                        }
                        machine.wait += 1.5;
                    }
                }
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
                machine.travel += ((next[0] - machine.feet[0]).powi(2)
                    + (next[2] - machine.feet[2]).powi(2))
                .sqrt();
            }
            machine.feet = next;
            if let Some(floor) = world.floor_under(next[0], next[2], next[1] + 0.6) {
                if (floor - next[1]).abs() <= 0.6 {
                    machine.feet[1] = floor;
                }
            }
        }
        // Memory becomes relationship after the walk, not during it: a machine that stopped to
        // socialise would not be working, and `:1376` asks it to disagree and keep working.
        self.relate();
    }

    /// Read the memories into relationships. Two machines that have worked the same place know
    /// each other; the same role counts for more than two different roles, and two different roles
    /// on one place disagree once and carry on. `:1375`, `:1376`.
    pub fn relate(&mut self) {
        let places: Vec<Vec<[f64; 3]>> = self.list.iter().map(|m| m.met.clone()).collect();
        let roles: Vec<Role> = self.list.iter().map(|m| m.role).collect();
        let ids: Vec<u32> = self.list.iter().map(|m| m.id).collect();
        for i in 0..self.list.len() {
            let mut knows: Vec<(u32, i32)> = Vec::new();
            let mut disagreements = 0u32;
            for j in 0..self.list.len() {
                if i == j {
                    continue;
                }
                let mut shared = 0i32;
                for place in &places[i] {
                    if places[j]
                        .iter()
                        .any(|other| (other[0] - place[0]).abs() < 0.5 && (other[2] - place[2]).abs() < 0.5)
                    {
                        shared += 1;
                    }
                }
                if shared == 0 {
                    continue;
                }
                if roles[i] == roles[j] {
                    knows.push((ids[j], shared * 2));
                } else {
                    knows.push((ids[j], shared));
                    disagreements += shared as u32;
                }
            }
            self.list[i].knows = knows;
            self.list[i].disagreements = disagreements;
        }
    }

    /// Let time pass in coarse steps. A routine is not driven by the frame rate or by the
    /// civilian: the same walk runs at a quarter-second step, so an hour away is an hour of work
    /// and not a frozen world. `:1373` machines work without the civilian present.
    pub fn unobserved(&mut self, world: &crate::world::World, seconds: f64) {
        let mut left = seconds.max(0.0);
        while left > 0.0 {
            let step = left.min(0.25);
            self.tick(world, step);
            left -= step;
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
