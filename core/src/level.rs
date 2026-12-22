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
    MAT_DOOR_FOUNDRY, MAT_DOOR_PUMP, MAT_FOUNDRY, MAT_GRATE, MAT_LAMP, MAT_LAMP_COOL, MAT_LAMP_RED,
    MAT_LAMP_PERSONAL, MAT_LAMP_SODIUM, MAT_MAP, MAT_PERSONAL_CLOTH, MAT_PERSONAL_TIN,
    MAT_PERSONAL_WOOD, MAT_PUMP, MAT_RUINED, MAT_SIGN, MAT_STEEL, MAT_TRACE_BOARD, MAT_TRACE_CARD,
    MAT_TRACE_LOCKER, MAT_TRACE_PEG,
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
    /// The leaf's material: a district's door is part of its vocabulary, `:1343`.
    pub door_mat: u8,
}

fn opening(side: Side, at: f32, width: f32, bottom: f32, top: f32, door: bool) -> Opening {
    Opening { side, at, width, bottom, top, door, door_mat: MAT_DOOR }
}

/// A door whose leaf carries the district's own material.
fn district_door(
    side: Side,
    at: f32,
    width: f32,
    bottom: f32,
    top: f32,
    door_mat: u8,
) -> Opening {
    Opening { side, at, width, bottom, top, door: true, door_mat }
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
    mat: u8,
) {
    let mid = (t0 + t1) * 0.5;
    let (mn, mx) = match side {
        Side::N | Side::S => ([u0, y0, mid - 0.06], [u1, y1, mid + 0.06]),
        Side::W | Side::E => ([mid - 0.06, y0, u0], [mid + 0.06, y1, u1]),
    };
    let _ = l.push(mn, mx, KIND_DOOR, mat);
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
            door_leaf(l, side, lo, hi, t0, t1, ob, ot, o.door_mat);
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

/// A room whose floor carries one rectangular hole, for a shaft a ladder goes through.
///
/// `civilians_game_contract.md:1344` needs a layer joined by a ladder, and a ladder through a
/// solid slab is a shaft with a hole in it: four slabs round the hole, so the floor stays one
/// floor and the hole is a gap in it, not a second room.
fn room_with_shaft(
    l: &mut Level,
    min: [f32; 3],
    max: [f32; 3],
    walls: &[Side],
    ops: &[Opening],
    thick: f32,
    hole: [f32; 4],
    floor_hole: bool,
    mat: u8,
) {
    let [hx0, hz0, hx1, hz1] = hole;
    let rings = |y0: f32, y1: f32| {
        [
            [min[0], y0, min[2], max[0], y1, hz0],
            [min[0], y0, hz1, max[0], y1, max[2]],
            [min[0], y0, hz0, hx0, y1, hz1],
            [hx1, y0, hz0, max[0], y1, hz1],
        ]
    };
    // `floor_hole` false cuts the hole in the roof instead: a collapsed ceiling is the same
    // gap in a slab, and `:1347` asks for ruin that is still walkable under it.
    let whole_slab = |y0: f32, y1: f32| vec![[min[0], y0, min[2], max[0], y1, max[2]]];
    let (low, high): (Vec<[f32; 6]>, Vec<[f32; 6]>) = if floor_hole {
        (rings(min[1] - 0.3, min[1]).to_vec(), whole_slab(max[1], max[1] + 0.3))
    } else {
        (whole_slab(min[1] - 0.3, min[1]), rings(max[1], max[1] + 0.3).to_vec())
    };
    for r in low.into_iter().chain(high) {
        if r[3] > r[0] && r[5] > r[2] {
            l.solid([r[0], r[1], r[2]], [r[3], r[4], r[5]], mat);
        }
    }
    for side in walls {
        wall_with_openings(l, *side, min, max, thick, ops);
    }
}

fn slab(l: &mut Level, min: [f32; 3], max: [f32; 3], mat: u8) {
    l.solid(min, max, mat);
}

/// A plaque or a plan on a wall: a thin solid with the signage material, so a landmark is a
/// thing in the world a civilian can see and stand at, `civilians_game_contract.md:279-287`.
fn sign(l: &mut Level, min: [f32; 3], max: [f32; 3], mat: u8) {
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

fn lamp_with(l: &mut Level, at: [f32; 3], mat: u8) {
    let _ = l.push(
        [at[0] - 0.22, at[1] - 0.08, at[2] - 0.22],
        [at[0] + 0.22, at[1] + 0.08, at[2] + 0.22],
        KIND_LAMP,
        mat,
    );
}

fn lamp(l: &mut Level, at: [f32; 3]) {
    lamp_with(l, at, MAT_LAMP);
}

/// The Phase 0 test facility: two rooms joined by a corridor, a machine hall,
/// a crawl duct, a stairwell with a gallery, a ladder shaft and an upper room.
pub fn test_facility() -> World {
    let mut l = Level::new();

    // A — intake hall. Spawn room. North door leads to the corridor; the south wall has
    // fallen in, and the ruin beyond it is a district, not a doorway to nothing (`:1347`).
    room(
        &mut l,
        [-5.0, 0.0, 4.0],
        [5.0, 3.3, 12.0],
        &[Side::N, Side::S, Side::W, Side::E],
        &[
            opening(Side::N, 0.0, 1.6, 0.0, 2.4, true),
            opening(Side::S, 0.0, 1.8, 0.0, 2.6, false),
            // The porter's alcove, west of the hall and clear of the plan on the wall (`:1386`).
            opening(Side::W, 5.7, 1.4, 0.0, 2.2, false),
            // A low service hatch, 0.9 m clear: a standing body is refused and a folded one goes
            // through. `:1420` the entity's own body is the key, not a key.
            opening(Side::W, 10.6, 0.8, 0.0, 1.3, false),
        ],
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
            // The pump house's door: a district behind its own door, `:1343`.
            district_door(Side::W, -9.0, 1.6, 0.0, 2.4, MAT_DOOR_PUMP),
            // A standing route to the stairwell. Measured 2026-12-10: with only the crawl duct
            // between them, a standing body could not reach the stairwell at all.
            opening(Side::E, -12.0, 1.6, 0.0, 2.4, true),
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
            // The foundry's door and the duct to its mezzanine, both on this wall.
            district_door(Side::E, -8.0, 1.6, 0.0, 2.4, MAT_DOOR_FOUNDRY),
            opening(Side::E, -10.6, 1.15, 3.85, 5.0, false),
            // The standing door from the machine hall, beside the crawl duct.
            opening(Side::W, -12.0, 1.6, 0.0, 2.4, true),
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
    // for the ladder. The hole sits 1.40 m clear of the north wall (z -13.70 to
    // -12.30) and 0.90 m clear of the east wall (x 19.80 to 20.70), so a 0.56 m
    // body has its 0.34 m turning room on both strips (`probes/T-MAREN-0005/width-fix-record.md`).
    slab(&mut l, [18.6, 3.6, -14.0], [21.0, 3.9, -12.3], MAT_STEEL);
    slab(&mut l, [18.6, 3.6, -11.1], [21.0, 3.9, -6.0], MAT_STEEL);
    slab(&mut l, [19.8, 3.6, -12.3], [21.0, 3.9, -11.1], MAT_STEEL);

    // Stairs: 11 risers of 0.35 m along the north wall, arriving at the gallery.
    // They are unchanged: the gallery hole moved west and south instead.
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
        [18.6, 0.0, -12.3],
        [19.8, 3.9, -11.1],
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

    // ---- Phase 2: the facility's districts, layers, ducts and ruin. ----
    // `contracts/civilians_game_contract.md:1338`. One set of boxes, no seam (`:1342`); a
    // district is a wall material, a lamp material and a sign beside its door (`:1343`);
    // layers are joined by stairs and ladders (`:1344`); the ducts bypass district doors and
    // need a crouch (`:1345`); the ruin is part of a district that still walks (`:1347`).

    // P — pump house, west of the machine hall, behind the machine hall's west door.
    room_with_shaft(
        &mut l,
        [-26.0, 0.0, -14.0],
        [-7.0, 4.0, -4.0],
        &[Side::N, Side::S, Side::W, Side::E],
        &[
            district_door(Side::E, -9.0, 1.6, 0.0, 2.4, MAT_DOOR_PUMP),
            opening(Side::W, -9.0, 1.8, 0.0, 2.6, false),
            // The fitter's alcove, through the pump house's north wall (`:1386`).
            opening(Side::N, -14.0, 1.4, 0.0, 2.2, false),
        ],
        0.3,
        [-24.0, -12.0, -18.0, -6.0],
        true,
        MAT_PUMP,
    );

    // The sump under the pump house: a lower layer joined by a ladder, not a lift (`:1344`).
    room(
        &mut l,
        [-25.0, -3.4, -13.0],
        [-17.0, 0.0, -5.0],
        &[Side::N, Side::S, Side::W, Side::E],
        // The duct leaves through this wall, so the gap is the duct's own lane.
        &[opening(Side::E, -10.4, 1.15, 0.0, 1.15, false)],
        0.3,
        false,
    );
    let _ = l.push(
        [-21.2, -3.4, -9.8],
        [-20.0, 0.0, -8.6],
        KIND_LADDER,
        MAT_GRATE,
    );

    // The service duct: 0.85 m wide, 1.15 m clear, from the sump to the foundry's basement. It
    // passes under two district doors, which is what `:1345` asks a maintenance route to do.
    room(
        &mut l,
        [-17.0, -3.4, -11.0],
        [27.0, -2.25, -9.85],
        &[Side::N, Side::S],
        &[],
        0.15,
        // Its own lid. Without one the duct is three metres tall and a standing body walks it;
        // measured 2026-12-10, `motion::clear` at 1.78 m returned true inside it.
        true,
    );

    // The foundry's basement: the duct's far end, reached by its own ladder.
    room(
        &mut l,
        [27.0, -3.4, -16.0],
        [41.0, -0.3, -4.0],
        &[Side::N, Side::S, Side::W, Side::E],
        &[opening(Side::W, -10.4, 1.15, 0.0, 1.15, false)],
        0.3,
        false,
    );
    let _ = l.push(
        [33.4, -3.4, -11.6],
        [34.6, 0.0, -10.4],
        KIND_LADDER,
        MAT_GRATE,
    );

    // F — foundry. Two storeys, its own rust walls and cold working light.
    room_with_shaft(
        &mut l,
        [27.0, 0.0, -16.0],
        [41.0, 7.2, -4.0],
        &[Side::N, Side::S, Side::W, Side::E],
        &[
            district_door(Side::W, -8.0, 1.6, 0.0, 2.4, MAT_DOOR_FOUNDRY),
            opening(Side::W, -10.6, 1.15, 3.85, 5.0, false),
            // The sweeper's alcove, through the foundry's south wall (`:1386`).
            opening(Side::S, 37.0, 1.4, 0.0, 2.2, false),
        ],
        0.3,
        [33.0, -12.0, 35.0, -10.0],
        true,
        MAT_FOUNDRY,
    );

    // The link between the machine hall and the stairwell: a standing corridor beside the crawl
    // duct, so a district is reachable without crouching through a service route (`:1342`).
    room(
        &mut l,
        [7.0, 0.0, -12.8],
        [13.0, 2.4, -11.2],
        &[Side::N, Side::S],
        &[],
        0.3,
        true,
    );

    // The link between the stairwell and the foundry: six metres of corridor in the same set
    // of boxes, because two rooms with a door each are not a connected complex (`:1342`).
    room(
        &mut l,
        [21.0, 0.0, -8.8],
        [27.0, 2.4, -7.2],
        &[Side::N, Side::S],
        &[],
        0.3,
        true,
    );

    // The mezzanine: a slab at 3.85 with the stair arriving at its edge, so the climb has
    // headroom all the way up (`:1344`).
    slab(&mut l, [27.0, 3.5, -16.0], [34.0, 3.85, -9.95], MAT_STEEL);
    // The stair is set off the west wall, because its solid mass ran through the door lane:
    // measured 2026-12-10, a body could not leave the link corridor into the foundry.
    stairs(&mut l, [29.7, 0.0, -5.0], [0.0, -1.0], 0.45, 0.35, 1.4, 11);

    // The duct from the stairwell gallery to the mezzanine, crouch height like the first.
    room(
        &mut l,
        [21.0, 3.85, -11.18],
        [27.0, 5.0, -10.02],
        &[Side::N, Side::S],
        &[],
        0.15,
        true,
    );

    // R — ruined wing south of the intake hall: the same district's walls, a fallen roof, a
    // partition with a gap and a rubble ramp a body can still walk over (`:1347`).
    room_with_shaft(
        &mut l,
        [-6.0, 0.0, 12.0],
        [6.0, 3.3, 23.0],
        &[Side::N, Side::S, Side::W, Side::E],
        &[opening(Side::N, 0.0, 1.8, 0.0, 2.6, false)],
        0.3,
        [-3.0, 17.0, 1.0, 20.5],
        false,
        MAT_RUINED,
    );
    slab(&mut l, [-6.0, 0.0, 15.8], [-2.0, 2.6, 16.1], MAT_RUINED);
    slab(&mut l, [1.0, 0.0, 15.8], [6.0, 2.6, 16.1], MAT_RUINED);
    slab(&mut l, [2.8, 0.0, 19.0], [5.6, 0.25, 22.2], MAT_CONCRETE);
    slab(&mut l, [3.2, 0.25, 19.4], [5.2, 0.5, 21.8], MAT_CONCRETE);
    slab(&mut l, [3.6, 0.5, 19.8], [4.8, 0.75, 21.4], MAT_CONCRETE);

    // The pump house's ruined end: the same district, collapsed, still walkable.
    room_with_shaft(
        &mut l,
        [-34.0, 0.0, -13.0],
        [-26.0, 3.3, -5.0],
        &[Side::N, Side::S, Side::W, Side::E],
        &[opening(Side::E, -9.0, 1.8, 0.0, 2.6, false)],
        0.3,
        [-33.0, -12.0, -30.0, -8.0],
        false,
        MAT_RUINED,
    );
    slab(&mut l, [-32.0, 0.0, -11.0], [-29.0, 1.2, -8.5], MAT_CONCRETE);

    // Signs: a plaque by each district door and a plan on the intake wall. They are the aid a
    // civilian navigates by, `:279-287`.
    sign(&mut l, [-7.05, 2.45, -8.3], [-6.85, 2.95, -7.5], MAT_SIGN);
    sign(&mut l, [26.85, 2.45, -7.3], [27.05, 2.95, -6.5], MAT_SIGN);
    sign(&mut l, [-1.0, 2.6, 11.85], [1.0, 3.0, 12.05], MAT_SIGN);
    sign(&mut l, [-4.85, 1.2, 7.6], [-4.65, 2.4, 9.6], MAT_MAP);

    // District light: sodium in the pump house, cold light in the foundry, emergency red in
    // the ruin.
    lamp_with(&mut l, [-16.0, 3.7, -9.0], MAT_LAMP_SODIUM);
    lamp_with(&mut l, [-22.0, 3.7, -12.0], MAT_LAMP_SODIUM);
    lamp_with(&mut l, [-12.0, 3.7, -6.5], MAT_LAMP_SODIUM);
    lamp_with(&mut l, [-20.0, 3.7, -6.5], MAT_LAMP_SODIUM);
    lamp_with(&mut l, [-21.0, -0.6, -9.0], MAT_LAMP_SODIUM);
    lamp_with(&mut l, [34.0, -1.0, -10.0], MAT_LAMP_COOL);
    lamp_with(&mut l, [34.0, 6.9, -10.0], MAT_LAMP_COOL);
    lamp_with(&mut l, [38.0, 6.9, -7.0], MAT_LAMP_COOL);
    lamp_with(&mut l, [29.0, 6.9, -14.0], MAT_LAMP_COOL);
    lamp_with(&mut l, [31.0, 6.9, -6.5], MAT_LAMP_COOL);
    lamp_with(&mut l, [38.0, 6.9, -13.0], MAT_LAMP_COOL);
    lamp_with(&mut l, [30.0, -1.0, -13.0], MAT_LAMP_COOL);
    lamp_with(&mut l, [0.0, 3.0, 16.0], MAT_LAMP_RED);
    lamp_with(&mut l, [-3.0, 3.0, 21.0], MAT_LAMP_RED);
    lamp_with(&mut l, [2.5, 3.0, 20.0], MAT_LAMP_RED);
    lamp_with(&mut l, [-4.0, 3.0, 17.5], MAT_LAMP_RED);
    lamp_with(&mut l, [-30.0, 3.0, -9.0], MAT_LAMP_RED);

    // ---- Phase 4: environmental narrative, starting with personal spaces. ----
    // `contracts/civilians_game_contract.md:1382`, objectives from `:1386` Personal spaces.
    // A personal space carries a history with what is in it, so `:1397` needs no exposition
    // scene: a bunk, a coat, a tin, a broom, a low warm light of its own. **No words.** The
    // family writer is not reachable from this machine, so no note, label or tally is invented;
    // every personal material below is an object and no personal space carries signage.

    // The porter's alcove, west of the intake hall.
    room(
        &mut l,
        [-9.0, 0.0, 4.6],
        [-5.0, 2.8, 6.8],
        &[Side::N, Side::S, Side::W, Side::E],
        &[opening(Side::E, 5.7, 1.4, 0.0, 2.2, false)],
        0.3,
        true,
    );
    // A bunk on four legs, not one solid box: a solid box has no space under it, and the tin
    // under this one is the point of it (`:1391`). Measured 2026-12-10: a boxed bunk hid its own
    // discovery inside its own geometry.
    for (x, z) in [(-8.6f32, 4.9f32), (-7.8, 4.9), (-8.6, 6.3), (-7.8, 6.3)] {
        slab(&mut l, [x, 0.0, z], [x + 0.2, 0.35, z + 0.2], MAT_PERSONAL_WOOD);
    }
    slab(&mut l, [-8.6, 0.35, 4.9], [-7.6, 0.5, 6.5], MAT_PERSONAL_CLOTH);
    // Clear of the lane a machine walks through the doorway at z 5.7: measured 2026-12-10, a
    // tin's corner at z 5.5 held the porter at the threshold for two minutes.
    slab(&mut l, [-6.6, 0.0, 4.95], [-6.1, 0.45, 5.35], MAT_PERSONAL_TIN);
    slab(&mut l, [-6.0, 0.0, 4.95], [-5.6, 0.45, 5.35], MAT_PERSONAL_WOOD);
    slab(&mut l, [-6.5, 0.0, 6.2], [-6.1, 0.45, 6.6], MAT_PERSONAL_WOOD);
    slab(&mut l, [-7.2, 1.4, 4.62], [-6.8, 2.0, 4.78], MAT_PERSONAL_CLOTH);
    // Under the bunk, below the frame: a tin somebody put there and did not come back for.
    // `:1391` optional discovery, found by going in and looking down.
    slab(&mut l, [-8.2, 0.02, 5.2], [-7.9, 0.18, 5.5], MAT_PERSONAL_TIN);
    // The fifth punch card, in the tin: `:1399` a later discovery that changes what the shift
    // board means, and `:1391` a thing that is not on the way.
    slab(&mut l, [-8.15, 0.10, 5.25], [-7.95, 0.16, 5.45], MAT_TRACE_CARD);
    lamp_with(&mut l, [-7.5, 2.6, 5.7], MAT_LAMP_PERSONAL);

    // The fitter's alcove, north of the pump house.
    room(
        &mut l,
        [-16.0, 0.0, -18.4],
        [-12.0, 2.8, -14.0],
        &[Side::N, Side::S, Side::W, Side::E],
        &[opening(Side::S, -14.0, 1.4, 0.0, 2.2, false)],
        0.3,
        true,
    );
    slab(&mut l, [-15.6, 0.8, -17.8], [-12.4, 1.0, -16.4], MAT_PERSONAL_WOOD);
    slab(&mut l, [-15.6, 0.0, -17.8], [-15.2, 0.8, -16.4], MAT_STEEL);
    slab(&mut l, [-14.6, 1.1, -17.6], [-14.0, 1.5, -17.0], MAT_PERSONAL_TIN);
    slab(&mut l, [-12.4, 1.4, -17.6], [-12.24, 2.0, -17.2], MAT_PERSONAL_CLOTH);
    slab(&mut l, [-13.2, 0.0, -15.6], [-12.7, 0.4, -15.1], MAT_PERSONAL_TIN);
    lamp_with(&mut l, [-14.0, 2.4, -16.2], MAT_LAMP_PERSONAL);

    // The sweeper's alcove, south of the foundry.
    room(
        &mut l,
        [35.0, 0.0, -4.0],
        [39.0, 2.6, 0.0],
        &[Side::N, Side::S, Side::W, Side::E],
        &[opening(Side::N, 37.0, 1.4, 0.0, 2.2, false)],
        0.3,
        true,
    );
    slab(&mut l, [35.6, 0.0, -2.4], [35.8, 1.6, -2.2], MAT_PERSONAL_WOOD);
    slab(&mut l, [35.5, 0.0, -2.6], [35.9, 0.15, -2.0], MAT_PERSONAL_CLOTH);
    // The tin stands clear of the alcove's walls, so a body can stand beside it: measured
    // 2026-12-10 on the playthrough walk, a tin 0.3 m from the south wall had a lane narrower than
    // the body and could not be reached at all.
    slab(&mut l, [37.6, 0.0, -2.6], [38.1, 0.5, -2.1], MAT_PERSONAL_TIN);
    slab(&mut l, [37.0, 0.0, -1.2], [37.6, 0.12, -0.6], MAT_PERSONAL_CLOTH);
    slab(&mut l, [36.2, 0.0, -0.9], [36.6, 0.45, -0.5], MAT_PERSONAL_WOOD);
    lamp_with(&mut l, [37.0, 2.3, -1.6], MAT_LAMP_PERSONAL);

    // ---- Phase 5 step 2: a sized opening. `:1420`. ----
    // The service stub behind the intake hall's hatch: 0.9 m clear the whole way, walls on three
    // sides, so the only way in is the hatch and the only body that goes in is a folded one.
    room(
        &mut l,
        [-7.6, 0.0, 9.9],
        [-5.0, 1.3, 11.3],
        &[Side::N, Side::S, Side::W],
        // The duct's mouth in the stub's west wall, so the stub is a passage.
        &[opening(Side::W, 10.6, 0.8, 0.0, 1.3, false)],
        0.3,
        true,
    );
    // The duct behind it, same clearance, so the stub is a passage and not a cupboard.
    room(
        &mut l,
        [-9.2, 0.0, 10.0],
        [-7.6, 1.3, 11.2],
        &[Side::N, Side::S, Side::W],
        &[],
        0.2,
        true,
    );
    // The lamp is at the far end of the duct, not in the hatch's sight line: measured
    // 2026-12-10, a lamp in the stub filled the frame and hid the body coming through it.
    lamp_with(&mut l, [-6.2, 1.2, 10.35], MAT_LAMP_PERSONAL);

    // ---- Phase 4 step 2: institutional traces. `:1387`. ----
    // The shift board keeps a peg for each slot that was signed and a hole for each that was not;
    // the card rack keeps a card for each punch; the locker bank keeps one door left open. The
    // count is the record. **No words**: no name, no number and no line of text is written.

    // The board on the intake hall's east wall: twelve slots in three rows of four.
    slab(&mut l, [4.56, 1.3, 8.4], [4.68, 2.1, 10.8], MAT_TRACE_BOARD);
    for (row, y) in [1.45f32, 1.7, 1.95].iter().enumerate() {
        // The bottom row is the shift that never signed: its four slots are empty.
        if row == 0 {
            continue;
        }
        for z in [8.6f32, 9.2, 9.8, 10.4] {
            slab(&mut l, [4.5, y - 0.03, z - 0.03], [4.58, y + 0.03, z + 0.03], MAT_TRACE_PEG);
        }
    }

    // The card rack below the plan: five slots, four cards.
    slab(&mut l, [4.56, 1.5, 7.0], [4.62, 1.9, 8.2], MAT_TRACE_LOCKER);
    for z in [7.2f32, 7.45, 7.7, 7.95] {
        slab(&mut l, [4.5, 1.55, z - 0.07], [4.56, 1.85, z + 0.07], MAT_TRACE_CARD);
    }

    // The locker bank, and the one door left open.
    for z in [8.4f32, 9.2, 10.0] {
        slab(&mut l, [4.5, 0.0, z], [4.98, 1.25, z + 0.7], MAT_TRACE_LOCKER);
    }
    // The leaf of the second locker, left slid aside by the last person in the room. It is a real
    // door, so the civilian can shut it and the room stays changed afterwards (`:1390`).
    let _ = l.push([4.44, 0.1, 9.3], [4.5, 1.2, 9.9], KIND_DOOR, MAT_TRACE_LOCKER);

    let mut doors = Vec::new();
    for (i, b) in l.brushes.iter().enumerate() {
        if b.kind == KIND_DOOR {
            doors.push(Door { id: b.id, brush: i, open: 0.0, target: 0.0 });
        }
    }
    // The locker's leaf starts slid aside: somebody left it open, and it is the civilian's to
    // shut (`:1390`).
    for door in &mut doors {
        if l.brushes[door.brush].mat == MAT_TRACE_LOCKER {
            door.open = 1.0;
            door.target = 1.0;
        }
    }

    // One lamp over the intake hall, so a test can reach its switch. `:1335` asks that a
    // lighting change be observable and persisted.
    lamp(&mut l, [-4.0, 3.1, 9.0]);

    World {
        brushes: l.brushes,
        doors,
        machines: crate::machines::Machines::facility(),
        time: 0.0,
        found_card: false,
        caught: false,
        hiding: crate::hiding::Hiding::default(),
        bang: None,
        story: crate::story::Story::default(),
        // The entity starts in the hall, at the far end from the civilian's bay. `:1404`
        // Its first errand is the hatch at the west wall of the intake hall, so the body is seen
        // folding into an opening it cannot walk into (`:1420`).
        entity: {
            let mut e = crate::threat::Entity::new([0.0, 0.0, 8.6]);
            // It stops in the hatch itself, so the folded body is where the opening is.
            e.target = [-5.2, 0.0, 10.6];
            e
        },
        body: crate::motion::Player::new([0.0, 0.0, 9.5]),
        camera: crate::camera::Camera::standard([0.0, 1.62, 9.5], crate::world::FAR_M),
        crouched: false,
        climbing: false,
        near_door: -1,
        near_lamp: -1,
        lamps: Vec::new(),
        pack: Vec::new(),
    }
}
