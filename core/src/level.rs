//! The Phase 0 test facility, authored as boxes.
//!
//! The level is Rust, not a data file, for one reason: collision, navigation
//! and the drawn geometry must be the same set of boxes. The renderer asks the
//! core for the brush list instead of loading its own copy.
//!
//! Layout (metres, y up, -Z is north):
//!
//! ```text
//!   z=-16  +-------------------+
//!          |  C  machine hall  |         +--------+
//!   z=-14  |                   |         | E hall |  +--- gallery at y=3.9
//!          |       (duct at z=-9.2) ---> | 7.2 m  |      (upper room G at x>21)
//!   z=-11  |                   |         |        |
//!   z=-6   +-------------------+         +--------+
//!                    ^ corridor
//!   z=+4   +-------------------+
//!          |  A  intake hall   |   <- spawn
//!   z=+12  +-------------------+
//! ```

use crate::world::{
    Brush, Door, World, KIND_DOOR, KIND_LADDER, KIND_LAMP, KIND_SOLID, MAT_CONCRETE, MAT_DOOR,
    MAT_GRATE, MAT_LAMP, MAT_STEEL,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    /// -Z wall
    N,
    /// +Z wall
    S,
    /// -X wall
    W,
    /// +X wall
    E,
}

#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub side: Side,
    pub at: f32,
    pub width: f32,
    pub bottom: f32,
    pub top: f32,
    pub door: bool,
}

fn opening(side: Side, at: f32, width: f32, bottom: f32, top: f32, door: bool) -> Opening {
    Opening { side, at, width, bottom, top, door }
}

struct Level {
    brushes: Vec<Brush>,
    next_id: u32,
}

impl Level {
    fn new() -> Self {
        Self { brushes: Vec::new(), next_id: 0 }
    }

    fn push(&mut self, min: [f32; 3], max: [f32; 3], kind: u8, mat: u8) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.brushes.push(Brush::new(min, max, kind, id, mat));
        id
    }

    fn solid(&mut self, min: [f32; 3], max: [f32; 3], mat: u8) {
        let _ = self.push(min, max, KIND_SOLID, mat);
    }
}

fn wall_box(
    l: &mut Level,
    side: Side,
    u0: f32,
    u1: f32,
    t0: f32,
    t1: f32,
    y0: f32,
    y1: f32,
    mat: u8,
) {
    if u1 <= u0 || y1 <= y0 {
        return;
    }
    let (mn, mx) = match side {
        Side::N | Side::S => ([u0, y0, t0], [u1, y1, t1]),
        Side::W | Side::E => ([t0, y0, u0], [t1, y1, u1]),
    };
    l.solid(mn, mx, mat);
}

fn door_leaf(
    l: &mut Level,
    side: Side,
    u0: f32,
    u1: f32,
    t0: f32,
    t1: f32,
    y0: f32,
    y1: f32,
) {
    let mid = (t0 + t1) * 0.5;
    let (mn, mx) = match side {
        Side::N | Side::S => ([u0, y0, mid - 0.06], [u1, y1, mid + 0.06]),
        Side::W | Side::E => ([mid - 0.06, y0, u0], [mid + 0.06, y1, u1]),
    };
    let _ = l.push(mn, mx, KIND_DOOR, MAT_DOOR);
}

fn wall_with_openings(
    l: &mut Level,
    side: Side,
    rmin: [f32; 3],
    rmax: [f32; 3],
    thick: f32,
    ops: &[Opening],
) {
    let (a0, a1, t0, t1, y0, y1) = match side {
        Side::N => (rmin[0], rmax[0], rmin[2], rmin[2] + thick, rmin[1], rmax[1]),
        Side::S => (rmin[0], rmax[0], rmax[2] - thick, rmax[2], rmin[1], rmax[1]),
        Side::W => (rmin[2], rmax[2], rmin[0], rmin[0] + thick, rmin[1], rmax[1]),
        Side::E => (rmin[2], rmax[2], rmax[0] - thick, rmax[0], rmin[1], rmax[1]),
    };
    let mut mine: Vec<Opening> = ops.iter().copied().filter(|o| o.side == side).collect();
    mine.sort_by(|a, b| a.at.partial_cmp(&b.at).unwrap_or(std::cmp::Ordering::Equal));
    let mut cursor = a0;
    for o in mine {
        let lo = (o.at - o.width * 0.5).max(a0);
        let hi = (o.at + o.width * 0.5).min(a1);
        if hi <= lo {
            continue;
        }
        if lo > cursor {
            wall_box(l, side, cursor, lo, t0, t1, y0, y1, MAT_CONCRETE);
        }
        let ob = (y0 + o.bottom).max(y0);
        let ot = (y0 + o.top).min(y1);
        if ob > y0 {
            wall_box(l, side, lo, hi, t0, t1, y0, ob, MAT_CONCRETE);
        }
        if ot < y1 {
            wall_box(l, side, lo, hi, t0, t1, ot, y1, MAT_CONCRETE);
        }
        if o.door && ot > ob {
            door_leaf(l, side, lo, hi, t0, t1, ob, ot);
        }
        cursor = hi;
    }
    if cursor < a1 {
        wall_box(l, side, cursor, a1, t0, t1, y0, y1, MAT_CONCRETE);
    }
}

fn room(
    l: &mut Level,
    min: [f32; 3],
    max: [f32; 3],
    walls: &[Side],
    ops: &[Opening],
    thick: f32,
    ceiling: bool,
) {
    l.solid(
        [min[0], min[1] - 0.3, min[2]],
        [max[0], min[1], max[2]],
        MAT_CONCRETE,
    );
    if ceiling {
        l.solid(
            [min[0], max[1], min[2]],
            [max[0], max[1] + 0.3, max[2]],
            MAT_CONCRETE,
        );
    }
    for side in walls {
        wall_with_openings(l, *side, min, max, thick, ops);
    }
}

fn slab(l: &mut Level, min: [f32; 3], max: [f32; 3], mat: u8) {
    l.solid(min, max, mat);
}

fn stairs(
    l: &mut Level,
    start: [f32; 3],
    dir: [f32; 2],
    run: f32,
    rise: f32,
    width: f32,
    count: usize,
) {
    let lateral = [-dir[1], dir[0]];
    for i in 0..count {
        let u0 = i as f32 * run;
        let u1 = (i as f32 + 1.0) * run;
        let top = start[1] + (i as f32 + 1.0) * rise;
        let x0 = start[0] + dir[0] * u0;
        let x1 = start[0] + dir[0] * u1;
        let z0 = start[2] + dir[1] * u0;
        let z1 = start[2] + dir[1] * u1;
        let half_x = lateral[0].abs() * width * 0.5;
        let half_z = lateral[1].abs() * width * 0.5;
        l.solid(
            [x0.min(x1) - half_x, start[1], z0.min(z1) - half_z],
            [x0.max(x1) + half_x, top, z0.max(z1) + half_z],
            MAT_STEEL,
        );
    }
}

fn lamp(l: &mut Level, at: [f32; 3]) {
    let _ = l.push(
        [at[0] - 0.22, at[1] - 0.08, at[2] - 0.22],
        [at[0] + 0.22, at[1] + 0.08, at[2] + 0.22],
        KIND_LAMP,
        MAT_LAMP,
    );
}

/// The Phase 0 test facility: two rooms joined by a corridor, a machine hall,
/// a crawl duct, a stairwell with a gallery, a ladder shaft and an upper room.
pub fn test_facility() -> World {
    let mut l = Level::new();

    // A — intake hall. Spawn room. North door leads to the corridor.
    room(
        &mut l,
        [-5.0, 0.0, 4.0],
        [5.0, 3.3, 12.0],
        &[Side::N, Side::S, Side::W, Side::E],
        &[opening(Side::N, 0.0, 1.6, 0.0, 2.4, true)],
        0.3,
        true,
    );

    // B — corridor. No end walls: its ends are the openings of A and C.
    room(
        &mut l,
        [-1.4, 0.0, -4.0],
        [1.4, 2.6, 4.0],
        &[Side::W, Side::E],
        &[],
        0.3,
        true,
    );

    // C — machine hall. South door from the corridor; east opening is the duct.
    room(
        &mut l,
        [-7.0, 0.0, -16.0],
        [7.0, 3.3, -4.0],
        &[Side::N, Side::S, Side::W, Side::E],
        &[
            opening(Side::S, 0.0, 1.6, 0.0, 2.4, true),
            opening(Side::E, -9.175, 0.85, 0.0, 1.15, false),
        ],
        0.3,
        true,
    );

    // D — crawl duct. Clear width 0.85 m, clear height 1.15 m: crouch only.
    room(
        &mut l,
        [7.0, 0.0, -9.75],
        [13.0, 1.15, -8.6],
        &[Side::N, Side::S],
        &[],
        0.15,
        true,
    );

    // E — stairwell hall, two storeys.
    room(
        &mut l,
        [13.0, 0.0, -14.0],
        [21.0, 7.2, -6.0],
        &[Side::N, Side::S, Side::W, Side::E],
        &[
            opening(Side::W, -9.175, 0.85, 0.0, 1.15, false),
            opening(Side::E, -12.75, 1.4, 3.9, 6.1, true),
        ],
        0.3,
        true,
    );

    // G — upper room, reached through the gallery door at y = 3.9–6.1.
    room(
        &mut l,
        [21.0, 3.9, -14.0],
        [26.0, 7.2, -10.0],
        &[Side::N, Side::S, Side::W, Side::E],
        &[opening(Side::W, -12.75, 1.4, 0.0, 2.2, false)],
        0.3,
        true,
    );

    // Gallery: a 1.6 m balcony along the east wall at y = 3.6–3.9, with a hole
    // for the ladder.
    slab(&mut l, [19.4, 3.6, -14.0], [21.0, 3.9, -13.4], MAT_STEEL);
    slab(&mut l, [19.4, 3.6, -12.2], [21.0, 3.9, -6.0], MAT_STEEL);
    slab(&mut l, [19.4, 3.6, -13.4], [19.5, 3.9, -12.2], MAT_STEEL);
    slab(&mut l, [20.7, 3.6, -13.4], [21.0, 3.9, -12.2], MAT_STEEL);

    // Stairs: 11 risers of 0.35 m along the north wall, arriving at the gallery.
    stairs(&mut l, [13.9, 0.0, -13.0], [1.0, 0.0], 0.5, 0.35, 1.4, 11);

    // Ladder shaft up through the gallery hole.
    // The ladder's top is the landing's top face (3.9). `civilians_game_contract.md:239`
    // makes a ladder a connection between layers, so the top rung is level with the
    // floor it serves: a body at the top is on the landing, not perching above it.
    // Measured 2026-12-10: a top of 4.05 held the body 0.15 m above the slab for ever,
    // because its feet came back below the ladder's top every gravity step and were
    // caught again. The jam at the hole edge that first suggested a raise was the
    // swept-move fault in `move_horizontal`, now clipped like the reference.
    let _ = l.push(
        [19.5, 0.0, -13.4],
        [20.7, 3.9, -12.2],
        KIND_LADDER,
        MAT_GRATE,
    );

    // A few machine blocks so the halls read as rooms, not bubbles.
    l.solid([-6.4, 0.0, -6.0], [-4.6, 1.4, -4.9], MAT_STEEL);
    l.solid([4.4, 0.0, -14.7], [6.4, 1.8, -13.2], MAT_STEEL);
    l.solid([-4.2, 0.0, -15.4], [-2.9, 1.1, -13.9], MAT_STEEL);
    l.solid([3.6, 0.0, 10.9], [4.6, 1.2, 11.6], MAT_STEEL);
    l.solid([20.2, 0.0, -7.2], [20.7, 1.0, -6.4], MAT_STEEL);

    // Lamps: sodium work lights at working height on each level.
    lamp(&mut l, [0.0, 3.1, 10.0]);
    lamp(&mut l, [-2.8, 3.1, 5.2]);
    lamp(&mut l, [0.0, 2.4, 0.0]);
    lamp(&mut l, [-4.4, 3.1, -7.2]);
    lamp(&mut l, [3.6, 3.1, -12.6]);
    lamp(&mut l, [9.9, 1.02, -9.2]);
    lamp(&mut l, [17.0, 2.6, -8.4]);
    lamp(&mut l, [17.0, 6.6, -12.4]);
    lamp(&mut l, [23.4, 6.6, -12.0]);
    lamp(&mut l, [23.4, 6.6, -13.4]);

    let mut doors = Vec::new();
    for (i, b) in l.brushes.iter().enumerate() {
        if b.kind == KIND_DOOR {
            doors.push(Door { id: b.id, brush: i, open: 0.0, target: 0.0 });
        }
    }

    // One lamp over the intake hall, so a test can reach its switch. `:1335` asks that a
    // lighting change be observable and persisted.
    lamp(&mut l, [-4.0, 3.1, 9.0]);

    World {
        brushes: l.brushes,
        doors,
        body: crate::motion::Player::new([0.0, 0.0, 9.5]),
        yaw: 0.0,
        pitch: 0.0,
        crouched: false,
        climbing: false,
        near_door: -1,
        near_lamp: -1,
        lamps: Vec::new(),
        pack: Vec::new(),
    }
}
