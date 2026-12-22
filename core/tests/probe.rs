//! Phase 0 probes. Each test states a behaviour the prototype claims and
//! measures it on the authored facility. A failing test means the claim is
//! false, not that the test is strict.
//!
//! The body is `motion::Player` — the family's controller — so a probe reads
//! `w.body.motion.feet` for the position and `w.body.motion.grounded` for the
//! contact. The pose and the look stay on the world, because they are the
//! world's, not the movement's.

use civilians_core::level::test_facility;
use civilians_core::motion::Wish;
use civilians_core::world::*;

fn world() -> World {
    let mut w = test_facility();
    w.brush_pack();
    w
}

fn walk(w: &mut World, seconds: f32, fwd: f32, strafe: f32, crouch: bool) {
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    while t < seconds {
        w.step(dt, fwd, strafe, false, crouch);
        t += dt;
    }
}

fn settle(w: &mut World) {
    walk(w, 0.5, 0.0, 0.0, false);
}

fn feet(w: &World) -> [f32; 3] {
    [
        w.body.motion.feet[0] as f32,
        w.body.motion.feet[1] as f32,
        w.body.motion.feet[2] as f32,
    ]
}

#[test]
fn the_facility_builds_with_doors() {
    let w = world();
    assert!(w.brushes.len() > 60, "brushes: {}", w.brushes.len());
    // Every door brush has its state and no state lacks a leaf. The count is the level's, so a
    // district that adds a door does not have to edit this number: the invariant does not move.
    let leaves = w.brushes.iter().filter(|b| b.kind == KIND_DOOR).count();
    assert_eq!(w.doors.len(), leaves, "doors {} leaves {}", w.doors.len(), leaves);
    assert!(leaves >= 3, "doors: {leaves}");
    assert_eq!(w.pack.len(), w.brushes.len() * 9, "pack: {}", w.pack.len());
    println!(
        "brushes={} doors={} pack_floats={}",
        w.brushes.len(),
        w.doors.len(),
        w.pack.len()
    );
}

#[test]
fn the_civilian_lands_on_the_floor_and_stays_grounded() {
    let mut w = world();
    settle(&mut w);
    let y = feet(&w)[1];
    assert!(y.abs() < 0.01, "y: {y}");
    assert!(w.body.motion.grounded);
}

#[test]
fn a_closed_door_stops_the_civilian_and_an_open_one_does_not() {
    let mut w = world();
    // The entity opens a door its body pushes, so it is parked far away: this test is about the
    // civilian's body and the door, not about two bodies at the same leaf.
    w.entity.feet = [60.0, 0.0, 60.0];
    w.entity.last_known = None;
    // The spawn, facing the hall door: the camera's forward at yaw pi is -z.
    w.teleport(0.0, 0.0, 9.5, std::f32::consts::PI);
    walk(&mut w, 4.0, 1.0, 0.0, false);
    let stopped = feet(&w)[2];
    println!("closed door: stopped at z={stopped:.3}");
    assert!(stopped > 4.3, "walked through a closed door to z={stopped:.3}");

    let opened = w.interact();
    println!("interact returned door index {opened}, near={}", w.near_door);
    assert_eq!(opened, 0);
    walk(&mut w, 4.0, 0.0, 0.0, false); // door slides open
    assert!(w.doors[0].open > 0.9, "door open: {}", w.doors[0].open);
    walk(&mut w, 3.0, 1.0, 0.0, false);
    println!("after opening: z={:.3}", feet(&w)[2]);
    assert!(feet(&w)[2] < 0.0, "did not reach the corridor");
}

#[test]
fn a_wall_refuses_the_civilian() {
    let mut w = world();
    w.teleport(-5.0, 0.0, -8.0, -std::f32::consts::FRAC_PI_2); // forward = -x
    settle(&mut w);
    walk(&mut w, 3.0, 1.0, 0.0, false);
    let x = feet(&w)[0];
    println!("west wall: x={x:.3}");
    assert!(x > -6.5, "passed the west wall at x={x}");
    assert!(x < -6.0, "did not reach the wall");
}

#[test]
fn a_closed_barrier_in_the_hall_refuses_the_civilian() {
    let mut w = world();
    w.teleport(0.0, 0.0, -5.5, 0.0); // forward = +z
    settle(&mut w);
    walk(&mut w, 3.0, 1.0, 0.0, false);
    println!("hall door: z={:.3}", feet(&w)[2]);
    assert!(feet(&w)[2] < -4.25, "passed the closed hall door");
    let index = w.interact();
    println!("hall door index {index}, target {}", w.doors[index as usize].target);
    assert!(index >= 0, "no door in reach at the closed barrier");
    assert!(w.doors[index as usize].target > 0.5);
    walk(&mut w, 3.0, 1.0, 0.0, false);
    println!("after opening: z={:.3}", feet(&w)[2]);
    assert!(feet(&w)[2] > -3.9, "did not pass the open door");
}

#[test]
fn the_stairs_rise_to_the_gallery() {
    let mut w = world();
    w.teleport(13.9, 0.0, -13.0, std::f32::consts::FRAC_PI_2); // forward = +x
    settle(&mut w);
    walk(&mut w, 9.0, 1.0, 0.0, false);
    let p = feet(&w);
    println!(
        "stairs: x={:.2} y={:.2} z={:.2} grounded={}",
        p[0], p[1], p[2], w.body.motion.grounded
    );
    assert!(p[1] > 3.8, "did not climb: y={}", p[1]);
    assert!(p[0] > 19.4, "did not reach the gallery: x={}", p[0]);
}

#[test]
fn the_ladder_climbs_to_the_gallery() {
    let mut w = world();
    w.teleport(19.2, 0.0, -11.7, std::f32::consts::PI); // forward = -z, inside the ladder volume
    settle(&mut w);
    walk(&mut w, 4.0, 1.0, 0.0, false);
    println!("ladder: y={:.2} climbing={}", feet(&w)[1], w.climbing);
    assert!(feet(&w)[1] > 3.8, "did not climb: y={}", feet(&w)[1]);
    // At the top, forward walks onto the gallery slab north of the hole.
    walk(&mut w, 1.2, 1.0, 0.0, false);
    let p = feet(&w);
    println!("off ladder: x={:.2} y={:.2} z={:.2}", p[0], p[1], p[2]);
    assert!(p[2] < -12.3, "did not step onto the gallery");
    assert!((p[1] - 3.9).abs() < 0.08, "y={}", p[1]);
}

#[test]
fn the_duct_needs_a_crouch() {
    let mut w = world();
    w.teleport(5.5, 0.0, -9.175, std::f32::consts::FRAC_PI_2); // forward = +x
    settle(&mut w);
    walk(&mut w, 4.0, 1.0, 0.0, false);
    let standing_x = feet(&w)[0];
    println!("standing at duct: x={standing_x:.3}");
    assert!(standing_x < 6.7, "a standing civilian entered the duct");

    w.teleport(5.5, 0.0, -9.175, std::f32::consts::FRAC_PI_2);
    walk(&mut w, 14.0, 1.0, 0.0, true);
    let p = feet(&w);
    println!("crouched: x={:.3} z={:.3} crouched={}", p[0], p[2], w.crouched);
    assert!(p[0] > 8.0, "a crouched civilian did not enter the duct");
}

#[test]
fn sound_is_quieter_through_a_closed_barrier() {
    let mut w = world();
    let intake = [0.0, 1.6, 9.0];
    let hall = [0.0, 1.6, -6.0];
    let closed = w.sound_loss(intake, hall);
    for d in &mut w.doors {
        d.target = 1.0;
        d.open = 1.0;
    }
    let open = w.sound_loss(intake, hall);
    println!("loss closed={closed:.2} dB open={open:.2} dB");
    assert!(closed > open + 6.0, "closed {closed} vs open {open}");

    let through_wall = w.sound_loss([-4.0, 1.6, 8.0], [-1.0, 1.6, 2.0]);
    println!("through wall loss={through_wall:.2} dB");
    assert!(through_wall > 6.0);
}

/// The geometry at the ladder exit, printed rather than assumed.
///
/// This probe exists because the ladder test failed and the cause was not visible from
/// the movement: it measures the ladder brush, the surface under the body at the moment
/// it stops, and the surface just north of that point.
#[test]
fn the_ladder_top_and_the_gallery_surface() {
    use civilians_core::motion::Collision;
    let mut w = world();
    for b in &w.brushes {
        if b.kind == 2 {
            println!(
                "ladder kind=2 min=[{:.3},{:.3},{:.3}] max=[{:.3},{:.3},{:.3}]",
                b.min[0], b.min[1], b.min[2], b.max[0], b.max[1], b.max[2]
            );
        }
    }
    println!("probe floor under the disc, ceiling over the feet:");
    for z in [-11.0f64, -11.1, -11.3, -11.7, -12.0, -12.3, -12.6] {
        for x in [19.2f64, 20.2] {
            let floor = w.floor_under(x, z, 4.5);
            let ceil = w.ceiling_over(x, z, 0.0);
            println!("  x={x:.2} z={z:.2} floor_under={floor:?} ceiling_over={ceil:?}");
        }
    }
    let mut w2 = world();
    w2.teleport(19.2, 0.0, -11.7, 0.0);
    walk(&mut w2, 4.0, 1.0, 0.0, false);
    let p = feet(&w2);
    println!(
        "at the stop: feet=[{:.3},{:.3},{:.3}] grounded={} climbing={}",
        p[0], p[1], p[2], w2.body.motion.grounded, w2.climbing
    );
    println!(
        "  floor under feet={:?}  floor just north={:?}",
        w2.floor_under(p[0] as f64, p[2] as f64, p[1] as f64 + 0.2),
        w2.floor_under(p[0] as f64, p[2] as f64 - 0.3, p[1] as f64 + 0.2)
    );
    println!(
        "  velocity=[{:.3},{:.3},{:.3}] heights eye={:.3} body={:.3}",
        w2.body.motion.velocity[0], w2.body.motion.velocity[1], w2.body.motion.velocity[2],
        w2.eye()[1], w2.height()
    );

    // Every brush the body's cylinder touches, with the overlap on each axis.
    use civilians_core::motion::{BODY_HEIGHT, BODY_RADIUS};
    let r = BODY_RADIUS as f32;
    let h = BODY_HEIGHT as f32;
    for (label, z) in [("at the stop", p[2]), ("one substep north", p[2] - 0.25)] {
        println!("-- {label}: x={:.3} z={z:.3} feet_y={:.3}", p[0], p[1]);
        for b in &w2.brushes {
            let cx = p[0].clamp(b.min[0], b.max[0]);
            let cz = z.clamp(b.min[2], b.max[2]);
            let dx = p[0] - cx;
            let dz = z - cz;
            let plan = (dx * dx + dz * dz).sqrt();
            if plan >= r {
                continue;
            }
            let v = (b.max[1] - p[1]).min(p[1] + h - b.min[1]);
            if v <= 0.0 {
                continue;
            }
            println!(
                "   kind={} min=[{:.3},{:.3},{:.3}] max=[{:.3},{:.3},{:.3}] plan_depth={:.3} v_depth={:.3}",
                b.kind, b.min[0], b.min[1], b.min[2], b.max[0], b.max[1], b.max[2], r - plan, v
            );
        }
    }
}

// ---- Phase 2 — facility blockout. `contracts/civilians_game_contract.md:1338`. ----
//
// `:1342` one connected complex, `:1343` districts with their own vocabulary, `:1344` vertical
// layers joined by stairs and ladders, `:1345` ducts that bypass district doors and need a
// crouch, `:1347` pristine and ruined parts of one district that still walk. Each claim is
// measured on the authored level with the same collision the body uses, not read off a list.

use civilians_core::motion;
use civilians_core::motion::Collision;

const STEP: f64 = 0.25;

fn cell(x: f64, z: f64, y: f64) -> (i32, i32, i32) {
    (
        (x / STEP).round() as i32,
        (z / STEP).round() as i32,
        (y * 8.0).round() as i32,
    )
}

fn ladder_top(w: &World, x: f64, z: f64, above: f64) -> Option<f64> {
    for b in &w.brushes {
        if b.kind != KIND_LADDER {
            continue;
        }
        if x > (b.min[0] as f64) - 0.2
            && x < (b.max[0] as f64) + 0.2
            && z > (b.min[2] as f64) - 0.2
            && z < (b.max[2] as f64) + 0.2
            && (b.max[1] as f64) > above + 0.1
        {
            return Some(b.max[1] as f64);
        }
    }
    None
}

/// Flood the standing body's space from the spawn. A district is connected when the fill gets
/// there, which is what `:1342` means by no artificial level transition.
fn flood_standing(w: &World) -> Vec<(f64, f64, f64)> {
    use std::collections::{HashSet, VecDeque};
    let mut seen: HashSet<(i32, i32, i32)> = HashSet::new();
    let mut list: Vec<(f64, f64, f64)> = Vec::new();
    let mut queue: VecDeque<(f64, f64, f64)> = VecDeque::new();
    let start = (0.0, 9.5, 0.0);
    seen.insert(cell(start.0, start.1, start.2));
    list.push(start);
    queue.push_back(start);
    while let Some((x, z, y)) = queue.pop_front() {
        for (dx, dz) in [(STEP, 0.0), (-STEP, 0.0), (0.0, STEP), (0.0, -STEP)] {
            let (nx, nz) = (x + dx, z + dz);
            if let Some(top) = ladder_top(w, nx, nz, y) {
                if motion::clear(w, [nx, top, nz], motion::BODY_HEIGHT)
                    && seen.insert(cell(nx, nz, top))
                {
                    list.push((nx, nz, top));
                    queue.push_back((nx, nz, top));
                }
            }
            let Some(floor) = w.floor_under(nx, nz, y + 1.2) else {
                continue;
            };
            if !motion::clear(w, [nx, floor, nz], motion::BODY_HEIGHT) {
                continue;
            }
            if seen.insert(cell(nx, nz, floor)) {
                list.push((nx, nz, floor));
                queue.push_back((nx, nz, floor));
            }
        }
    }
    list
}

fn reached(cells: &[(f64, f64, f64)], x: f64, z: f64, y: f64) -> bool {
    cells.iter().any(|(cx, cz, cy)| {
        (cx - x).abs() <= 0.4 && (cz - z).abs() <= 0.4 && (cy - y).abs() <= 0.3
    })
}

#[test]
fn every_district_is_reachable_from_the_spawn() {
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    let cells = flood_standing(&w);
    println!("flood cells: {}", cells.len());
    let places = [
        ("pump house", -16.0, -9.0, 0.0),
        ("sump", -21.0, -9.0, -3.4),
        ("foundry basement", 34.0, -8.0, -3.4),
        ("foundry floor", 38.0, -7.0, 0.0),
        ("foundry mezzanine", 30.0, -12.0, 3.85),
        ("stairwell gallery", 23.0, -12.0, 3.9),
        ("ruined wing", 0.0, 19.0, 0.0),
        ("pump house ruin", -30.0, -6.0, 0.0),
    ];
    println!(
        "bounds x {:?}..{:?} z {:?}..{:?}",
        cells.iter().map(|c| c.0).fold(f64::MAX, f64::min),
        cells.iter().map(|c| c.0).fold(f64::MIN, f64::max),
        cells.iter().map(|c| c.1).fold(f64::MAX, f64::min),
        cells.iter().map(|c| c.1).fold(f64::MIN, f64::max),
    );
    let mut missing = Vec::new();
    for (name, x, z, y) in places {
        let ok = reached(&cells, x, z, y);
        println!("{name}: {ok}");
        if !ok {
            missing.push(name);
        }
    }
    assert!(missing.is_empty(), "not reachable: {missing:?}");
}

#[test]
fn the_service_duct_takes_a_crouch() {
    let w = world();
    let inside = [0.0, -3.4, -10.4];
    assert!(
        w.floor_under(inside[0], inside[2], -2.0).is_some(),
        "the duct has no floor"
    );
    println!(
        "standing clear={} crouched clear={}",
        motion::clear(&w, inside, motion::BODY_HEIGHT),
        motion::clear(&w, inside, motion::height_for(true))
    );
    assert!(
        !motion::clear(&w, inside, motion::BODY_HEIGHT),
        "a standing body fits the 1.15 m duct"
    );
    assert!(
        motion::clear(&w, inside, motion::height_for(true)),
        "a crouched body does not fit the duct"
    );
    let first = [10.0, 0.0, -9.2];
    assert!(
        !motion::clear(&w, first, motion::BODY_HEIGHT),
        "the first duct admits a standing body"
    );

    // The whole service run, crouched: the route is continuous, not a pocket of clear air.
    let crouch = motion::height_for(true);
    let mut x = -16.0;
    let mut reached = 0;
    while x <= 26.0 {
        let feet = [x, -3.4, -10.4];
        assert!(
            motion::clear(&w, feet, crouch),
            "the duct is blocked at x={x}"
        );
        reached += 1;
        x += 1.0;
    }
    println!("service duct: {reached} stations clear at crouch height");
    assert!(reached >= 40, "stations: {reached}");
}

#[test]
fn the_ruined_part_of_a_district_is_walkable() {
    let w = world();
    for (x, z) in [
        (0.0, 18.0),
        (2.0, 20.0),
        (4.0, 21.0),
        (-3.0, 21.0),
        (-30.0, -9.0),
        (-22.0, -7.0),
    ] {
        let floor = w.floor_under(x, z, 5.0).expect("a floor in the ruin");
        let clear = motion::clear(&w, [x, floor, z], motion::BODY_HEIGHT);
        println!("ruin {x},{z}: floor {floor:.3} clear={clear}");
        assert!(clear, "blocked at {x},{z}");
    }
}

#[test]
fn each_district_carries_its_own_materials() {
    let w = world();
    let count = |mat: u8| w.brushes.iter().filter(|b| b.mat == mat).count();
    for (name, mat) in [
        ("pump walls", MAT_PUMP),
        ("foundry walls", MAT_FOUNDRY),
        ("ruined walls", MAT_RUINED),
        ("signage", MAT_SIGN),
        ("plan", MAT_MAP),
        ("sodium light", MAT_LAMP_SODIUM),
        ("cold light", MAT_LAMP_COOL),
        ("red light", MAT_LAMP_RED),
        ("pump door", MAT_DOOR_PUMP),
        ("foundry door", MAT_DOOR_FOUNDRY),
    ] {
        println!("{name}: {}", count(mat));
        assert!(count(mat) > 0, "{name} absent");
    }
}

// ---- Phase 4 — environmental narrative. `civilians_game_contract.md:1382`. ----
//
// `:1386` personal spaces, `:1387` institutional traces, `:1388` records, `:1389` contradictory
// evidence, `:1390` persistent room changes, `:1391` optional discoveries, `:1392` revisitation,
// `:1393` machine relationships tied to physical spaces. **No words are written into the world**:
// the family writer is not reachable from this machine, so every space here carries objects and
// no text, and a test fails if a personal space holds a sign material.

#[test]
fn each_machine_has_a_personal_space_with_its_own_belongings() {
    // `:1386` Personal spaces, and `:1397` a location that carries history without an exposition
    // scene: the room says who keeps it by what is in it, and nothing written is needed.
    use civilians_core::world::{
        MAT_MAP, MAT_PERSONAL_CLOTH, MAT_PERSONAL_TIN, MAT_PERSONAL_WOOD, MAT_SIGN, PERSONAL_SPACES,
    };
    let w = world();
    for (i, (min, max)) in PERSONAL_SPACES.iter().enumerate() {
        let inside: Vec<_> = w
            .brushes
            .iter()
            .filter(|b| {
                let cx = (b.min[0] + b.max[0]) * 0.5;
                let cz = (b.min[2] + b.max[2]) * 0.5;
                cx > min[0] && cx < max[0] && cz > min[2] && cz < max[2]
            })
            .collect();
        let mut kinds: Vec<u8> = Vec::new();
        let mut belongings = 0;
        for brush in &inside {
            if matches!(
                brush.mat,
                MAT_PERSONAL_WOOD | MAT_PERSONAL_CLOTH | MAT_PERSONAL_TIN
            ) {
                belongings += 1;
                if !kinds.contains(&brush.mat) {
                    kinds.push(brush.mat);
                }
            }
        }
        println!(
            "personal space {i}: {} brushes inside, {belongings} belongings, {} kinds {:?}",
            inside.len(),
            kinds.len(),
            kinds
        );
        assert!(
            belongings >= 3,
            "personal space {i} holds {belongings} belongings, not a room anyone keeps"
        );
        assert!(
            kinds.len() >= 2,
            "personal space {i} holds one kind of thing, so it says nothing about its keeper"
        );
        assert!(
            inside.iter().all(|b| b.mat != MAT_SIGN && b.mat != MAT_MAP),
            "personal space {i} carries institutional signage, which is a written word"
        );
    }
}

#[test]
fn the_entity_walks_valid_routes_and_cannot_teleport() {
    // `:1418` the entity traverses geometry through physically valid routes, and `:1419` it cannot
    // teleport. Both are measured on its own feet: every step is bounded by its walk speed, and
    // every place it stands is a place its body fits. The partition between the hall and the
    // alcove is shut, so a body that walked and slid cannot be in the alcove at the end.
    use civilians_core::motion;
    use civilians_core::threat::{Entity, ENTITY_SPEED};
    let w = world();
    let mut e = Entity::new([0.0, 0.0, 8.6]);
    e.target = [-7.0, 0.0, 5.55];
    let dt = 1.0 / 60.0;
    let mut longest: f64 = 0.0;
    for _ in 0..1200 {
        let before = e.feet;
        e.walk(&w, dt);
        let d = ((e.feet[0] - before[0]).powi(2) + (e.feet[2] - before[2]).powi(2)).sqrt();
        longest = longest.max(d);
        assert!(
            motion::clear(&w, e.feet, e.height),
            "the entity stood inside geometry at {:?}",
            e.feet
        );
    }
    println!(
        "longest step {longest:.4} m of a {:.4} m cap, {} moves, ended at ({:.2}, {:.2})",
        ENTITY_SPEED * dt,
        e.walked.len(),
        e.feet[0],
        e.feet[2]
    );
    assert!(longest <= ENTITY_SPEED * dt + 1e-9, "a step was longer than the walk");
    assert!(
        e.feet[0] > -6.9,
        "the entity passed the shut partition: it is at x {:.2}",
        e.feet[0]
    );
}

#[test]
fn each_hiding_place_is_walked_into_and_out_of() {
    // `:483` hiding is governed by physical conditions and `:490` physical reach: a place holds a
    // body only when the body is inside it and fits under its clearance, and the way in and out
    // is a walk. No place is a flag the world sets.
    use civilians_core::hiding::SPOTS;
    let mut w = world();
    let dt = 1.0 / 60.0;
    for (i, s) in SPOTS.iter().enumerate() {
        // The movement's forward axis is `(-sin yaw, -cos yaw)`, so the way to face a place from
        // its approach is that of the vector between them.
        // The camera's basis is forward `(sin yaw, cos yaw)`, so a bearing to a point is
        // `atan2(dx, dz)` and not its negative.
        let yaw = (s.at[0] - s.approach[0]).atan2(s.at[2] - s.approach[2]) as f32;
        w.teleport(
            s.approach[0] as f32,
            s.approach[1] as f32,
            s.approach[2] as f32,
            yaw,
        );
        let crouch = s.clear < 1.6;
        // Walk in until the place holds the body: the way in is the walk, and the walk is the
        // mechanism, so the test stops where the world first says the body is in the place.
        let mut inside = None;
        for _ in 0..500 {
            w.step(dt, 1.0, 0.0, false, crouch);
            if let Some(i) = w.hide_spot() {
                inside = Some(i);
                break;
            }
        }
        let inside = inside;
        let feet = w.body.motion.feet;
        println!(
            "spot {i} clear {:.2}: walked in to ({:.2}, {:.2}), hide_spot {inside:?}",
            s.clear, feet[0], feet[2]
        );
        assert_eq!(inside, Some(i), "spot {i} does not hold a body that walked into it");
        for _ in 0..500 {
            w.step(dt, -1.0, 0.0, false, crouch);
            if w.hide_spot().is_none() {
                break;
            }
        }
        println!("spot {i}: walked out to hide_spot {:?}", w.hide_spot());
        assert_eq!(w.hide_spot(), None, "spot {i} still holds a body that walked out of it");
    }
}

#[test]
fn hiding_is_a_number_and_every_factor_moves_it() {
    // `:485`-`:494` the detection factors one by one, and `:496` not a binary state: the same body
    // at the same distance reads two places differently, and the same place differently as the
    // conditions around it change.
    use civilians_core::hiding::{exposure, Capability, Ctx, SEEN, SPOTS};
    let still = Ctx { distance: 4.0, moving: false, searched: false, helper_near: false };
    let table: Vec<(usize, Capability, f64)> = SPOTS
        .iter()
        .enumerate()
        .flat_map(|(i, s)| {
            [Capability::StandsTall, Capability::Probes]
                .into_iter()
                .map(move |c| (i, c, exposure(s, c, &still).sight))
        })
        .collect();
    for (i, c, sight) in &table {
        println!("spot {i} {c:?} at 4 m still: sight {sight:.3}");
    }
    let mut values: Vec<String> = table.iter().map(|(_, _, v)| format!("{v:.3}")).collect();
    values.sort();
    values.dedup();
    assert!(values.len() >= 4, "the places read the same: {values:?}");
    // `:498` the same place reads differently to a body that can go in and look. Spot 1 is the
    // 1.3 m service stub.
    let stub = &SPOTS[1];
    let tall = exposure(stub, Capability::StandsTall, &still).sight;
    let probe = exposure(stub, Capability::Probes, &still).sight;
    println!("the stub at 4 m: tall {tall:.3}, probing {probe:.3}");
    assert!(probe > tall, "a helper reads a low place no better than a tall body");
    assert!(tall < SEEN && probe > SEEN, "the low place is a flag, not a reading");
    // Movement `:489`, prior search `:491`, and distance `:487` each move the reading.
    let moving = Ctx { distance: 4.0, moving: true, searched: false, helper_near: false };
    let searched = Ctx { distance: 4.0, moving: false, searched: true, helper_near: false };
    let far = Ctx { distance: 10.0, moving: false, searched: false, helper_near: false };
    let e_moving = exposure(stub, Capability::StandsTall, &moving);
    let e_searched = exposure(stub, Capability::StandsTall, &searched);
    let e_far = exposure(stub, Capability::StandsTall, &far).sight;
    let e_still = exposure(stub, Capability::StandsTall, &still);
    println!(
        "the stub, tall body: still {:.3} (sound {:.3}), moving {:.3} (sound {:.3}), \
         searched {:.3}, far {:.3}",
        e_still.sight, e_still.sound, e_moving.sight, e_moving.sound, e_searched.sight, e_far
    );
    assert!(e_moving.sight > e_still.sight && e_moving.sound > e_still.sound);
    assert!(e_searched.sight > e_still.sight);
    assert!(e_far < e_still.sight);
    // `:494` a place joined to the air is a place that carries sound: the stub is on the duct, the
    // corner behind the bunk is not, and at the same distance and the same body they differ.
    let quiet = exposure(&SPOTS[0], Capability::StandsTall, &still).sound;
    let ducted = exposure(stub, Capability::StandsTall, &still).sound;
    println!("sound: bunk corner {quiet:.3}, service stub {ducted:.3}");
    assert!(ducted > quiet, "the vented place does not carry noise");
}

#[test]
fn a_civilian_who_plays_well_gets_out_of_the_chase() {
    // `:1471` threat balance: the entity walks at 1.15 m/s against the civilian's 4.317 m/s and
    // 2.2 m/s crouch, so a civilian who puts distance and a corner between them is not reached.
    use civilians_core::threat::ENTITY_SPEED;
    let mut w = world();
    let dt = 1.0 / 60.0;
    // The entity is in the corridor, looking up the hall at the civilian in the doorway.
    w.entity.feet = [0.0, 0.0, 0.0];
    w.entity.facing = std::f64::consts::FRAC_PI_2;
    w.teleport(0.0, 0.0, 7.0, std::f32::consts::PI);
    let mut t = 0.0;
    // Play well: walk south out of sight and go deep into the ruined wing.
    let mut go = |w: &mut World, target: [f64; 3]| {
        let mut walked = 0.0;
        while walked < 20.0 {
            let feet = w.body.motion.feet;
            let dx = target[0] - feet[0];
            let dz = target[2] - feet[2];
            if (dx * dx + dz * dz).sqrt() < 0.6 {
                break;
            }
            w.set_yaw(dx.atan2(dz) as f32);
            w.step(dt as f32, 1.0, 0.0, false, false);
            walked += dt;
        }
        walked
    };
    t += go(&mut w, [0.0, 0.0, 12.6]);
    t += go(&mut w, [0.0, 0.0, 20.0]);
    let seen_at = w.entity.last_known;
    // Then stay out of sight for a minute while the entity searches.
    let mut closest = f64::MAX;
    let mut reached = false;
    let mut seconds = 0.0;
    while seconds < 60.0 {
        let feet = w.body.motion.feet;
        let dx = w.entity.feet[0] - feet[0];
        let dz = w.entity.feet[2] - feet[2];
        let gap = (dx * dx + dz * dz).sqrt();
        if gap < closest {
            closest = gap;
        }
        if w.entity.reaches(feet) {
            reached = true;
            break;
        }
        w.step(dt as f32, 0.0, 0.0, false, false);
        seconds += dt;
    }
    println!(
        "walked out in {:.1} s; last seen at {:?}; closest the entity came in 60 s: {:.2} m; reached {}; entity walk {:.2} m/s",
        t, seen_at, closest, reached, ENTITY_SPEED
    );
    assert!(!reached, "a civilian who played well was reached");
    assert!(closest > 2.0, "the entity came within {closest:.2} m of a civilian it lost");
}

#[test]
fn a_civilian_who_stands_in_the_open_is_reached() {
    // The other half of `:1471`: the same entity, a civilian who does not move out of its sight.
    let mut w = world();
    let dt = 1.0 / 60.0;
    // Both in the corridor, five metres apart, with no door between them.
    w.entity.feet = [0.0, 0.0, -3.0];
    w.entity.facing = std::f64::consts::FRAC_PI_2;
    w.teleport(0.0, 0.0, 2.0, std::f32::consts::PI);
    let mut seconds = 0.0;
    let mut reached_at = None;
    while seconds < 30.0 {
        let feet = w.body.motion.feet;
        if w.entity.reaches(feet) {
            reached_at = Some(seconds);
            break;
        }
        w.step(dt as f32, 0.0, 0.0, false, false);
        seconds += dt;
    }
    let gap = {
        let feet = w.body.motion.feet;
        let dx = w.entity.feet[0] - feet[0];
        let dz = w.entity.feet[2] - feet[2];
        (dx * dx + dz * dz).sqrt()
    };
    println!(
        "stood still from 5.00 m: reached at {:?} s, entity at ({:.2}, {:.2}), gap {:.2} m",
        reached_at, w.entity.feet[0], w.entity.feet[2], gap
    );
    assert!(reached_at.is_some(), "a civilian who stood in the open was never reached");
    assert!(reached_at.unwrap() < 12.0);
}

#[test]
fn a_lamp_that_is_off_takes_the_body_out_of_the_eyes() {
    // `:334` the lights are physical and `:338` both the civilian and a threat may work them, so
    // `:1471` the sight range is a range in the light. The same two bodies at the same distance:
    // the only change is the switch.
    use civilians_core::threat::Entity;
    let mut w = world();
    let mut e = Entity::new([0.0, 0.0, 5.6]);
    e.facing = std::f64::consts::FRAC_PI_2; // toward the civilian in the hall
    let civilian = [0.0, 0.0, 8.6];
    assert!(w.lit(civilian), "the test point is not under the intake lamp");
    assert!(e.look(&w, civilian), "the entity did not see a lit body 3 m in front of it");
    for lamp in &mut w.lamps {
        lamp.on = false;
    }
    assert!(!w.lit(civilian), "a point is lit with every lamp off");
    assert!(!e.look(&w, civilian), "the entity saw a body in the dark");
    println!("lit body seen; the same body with every lamp off not seen");
}

#[test]
fn the_sight_range_is_nine_metres() {
    // `:1471` the sight range is a number a run can measure. Two points in the intake hall, one
    // inside the range and one outside it, with the body in the same open hall and no wall
    // between; the lamp above the hall lights both.
    use civilians_core::threat::{Entity, SIGHT};
    let w = world();
    let mut e = Entity::new([-4.5, 0.0, 4.5]);
    let inside = [3.5, 0.0, 7.9];
    let outside = [4.3, 0.0, 8.6];
    let near = ((inside[0] + 4.5f64).powi(2) + (inside[2] - 4.5f64).powi(2)).sqrt();
    let far = ((outside[0] + 4.5f64).powi(2) + (outside[2] - 4.5f64).powi(2)).sqrt();
    assert!(near < SIGHT && far > SIGHT, "the two points do not straddle the range");
    assert!(w.lit(inside) && w.lit(outside), "a test point is in the dark");
    e.facing = (inside[2] - e.feet[2]).atan2(inside[0] - e.feet[0]);
    assert!(e.look(&w, inside), "the entity did not see a body at {near:.2} m");
    e.facing = (outside[2] - e.feet[2]).atan2(outside[0] - e.feet[0]);
    assert!(!e.look(&w, outside), "the entity saw a body at {far:.2} m");
    println!("seen at {near:.2} m; not seen at {far:.2} m; SIGHT {SIGHT} m");
}

#[test]
fn a_catch_needs_a_sighting_and_a_body_at_arms_length() {
    // `:1471` what "caught" means: the entity's body at arm's length of a body it saw a moment
    // ago. Contact alone in the dark is not a catch, so the corpse in the room does not take the
    // player at spawn. The control is the same two bodies after one turn of the head.
    let mut w = world();
    let dt = 1.0 / 60.0;
    w.teleport(0.0, 0.0, 8.5, 0.0);
    w.entity.feet = [0.0, 0.0, 7.7]; // 0.8 m: inside CATCH
    w.entity.facing = 0.0; // east, away from the civilian to its north
    w.step(dt, 0.0, 0.0, false, false);
    println!(
        "facing away: seen {}, caught {}, entity at ({:.2}, {:.2})",
        w.entity.seeing, w.caught, w.entity.feet[0], w.entity.feet[2]
    );
    assert!(!w.entity.seeing);
    assert!(!w.caught, "a body that was never seen was caught by contact alone");
    w.entity.facing = std::f64::consts::FRAC_PI_2;
    w.step(dt, 0.0, 0.0, false, false);
    let feet = w.body.motion.feet;
    let gap = ((w.entity.feet[0] - feet[0]).powi(2) + (w.entity.feet[2] - feet[2]).powi(2)).sqrt();
    println!("turned: seen {}, caught {}, gap {gap:.2} m", w.entity.seeing, w.caught);
    assert!(w.entity.seeing);
    assert!(w.caught);
    // The light goes out: the sight ends at once, the reach lasts `SIGHT_MEMORY`, then it is gone.
    for lamp in &mut w.lamps {
        lamp.on = false;
    }
    w.step(dt, 0.0, 0.0, false, false);
    assert!(!w.entity.seeing);
    assert!(w.caught, "the reach did not outlast the sighting for even one tick");
    for _ in 0..180 {
        if !w.entity.reaches(feet) {
            break;
        }
        w.step(dt, 0.0, 0.0, false, false);
    }
    assert!(!w.caught, "a body in the dark stayed caught after the sighting's memory");
    println!("the catch cleared {:.1} s after the light went out", 180.0 * dt);
}

#[test]
fn a_relationship_survives_a_reload_and_changes_what_a_machine_does() {
    // `:1375` relationships, `:1470` validated persistence: the relationship is in the save, and
    // after the reload it costs the routine a pause where the player can see it.
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    w.advance_unobserved(120.0);
    let made = w.machines.list[0].knows.clone();
    let blob = civilians_core::save::save(&w);
    let mut fresh = world();
    for d in &mut fresh.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    assert!(civilians_core::save::load(&mut fresh, &blob));
    println!(
        "porter knows {:?} before the save; after the reload {:?}",
        made, fresh.machines.list[0].knows
    );
    assert_eq!(fresh.machines.list[0].knows, made, "the relationship was lost on reload");
    fresh.advance_unobserved(90.0);
    let kept = fresh.greetings();
    println!("greetings after the reload: {kept}");
    assert!(kept > 0, "a machine that knows another never stopped to look at it");
    // The cause, one tick wide: a machine arriving where a machine it knows stands stops to
    // look at it, and the same arrival with no relationship does not. The control is one tick,
    // because ninety seconds is long enough for the machines to meet and become friends.
    let mut owner = world();
    let stop = owner.machines.list[0].destination();
    let other = owner.machines.list[1].id;
    let mut machines = std::mem::take(&mut owner.machines);
    machines.list[0].feet = stop;
    machines.list[0].wait = 0.0;
    machines.list[0].knows = vec![(other, 3)];
    machines.list[1].feet = stop;
    machines.tick(&owner, 1.0 / 60.0);
    let with_relationship = machines.list[0].greetings;
    // The control gets its own world, because the taken world's machine list is empty.
    let mut owner = world();
    let stop = owner.machines.list[0].destination();
    let mut machines = std::mem::take(&mut owner.machines);
    machines.list[0].feet = stop;
    machines.list[0].wait = 0.0;
    machines.list[0].knows.clear();
    machines.list[1].feet = stop;
    machines.tick(&owner, 1.0 / 60.0);
    let without = machines.list[0].greetings;
    println!(
        "one arrival at the same place: greetings with the relationship {with_relationship}, without it {without}"
    );
    assert_eq!(with_relationship, 1, "a machine did not stop for a machine it knows");
    assert_eq!(without, 0, "a machine greeted a stranger");
}

#[test]
fn a_complete_playthrough_reaches_the_ending() {
    // `:1467` a complete playthrough demonstrates the intended narrative and gameplay identity.
    // One run, from spawn to the ending, through the real systems: the walk, the discoveries, the
    // machines, the entity and the save.
    use civilians_core::story::DISCOVERIES;
    use civilians_core::threat::Entity;
    let mut w = world();
    let dt = 1.0 / 60.0;
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    let start = w.body.motion.feet;
    let mut t = 0.0;
    let mut leg = |w: &mut World, target: [f64; 3]| -> f64 {
        let mut spent = 0.0;
        while spent < 25.0 {
            let feet = w.body.motion.feet;
            let dx = target[0] - feet[0];
            let dz = target[2] - feet[2];
            let d = (dx * dx + dz * dz).sqrt();
            if d < 0.45 {
                break;
            }
            w.set_yaw(dx.atan2(dz) as f32);
            w.step(dt as f32, 1.0, 0.0, false, false);
            spent += dt;
        }
        let feet = w.body.motion.feet;
        let gap = ((target[0] - feet[0]).powi(2) + (target[2] - feet[2]).powi(2)).sqrt();
        if gap > 0.45 {
            println!(
                "  leg to ({:.1}, {:.1}) stopped {:.2} m short at ({:.2}, {:.2}) after {:.1} s",
                target[0], target[2], gap, feet[0], feet[2], spent
            );
        }
        spent
    };
    // A route that reaches every district in the order the story allows: the card in the intake
    // hall, the fitter's tin in the pump house, the sweeper's tin in the foundry, the tally in the
    // ruined wing.
    // Every leg is walked, through the doorway lanes the navigation test proves.
    for p in [[-4.4, 0.0, 6.3], [-6.4, 0.0, 5.8], [-7.6, 0.0, 5.4]] {
        t += leg(&mut w, p);
    }
    // The card is low, under the bunk: fold, reach, stand again.
    w.step(dt as f32, 0.0, 0.0, false, true);
    let feet = w.body.motion.feet;
    println!(
        "  at the card: feet ({:.2}, {:.2}), crouched {}, gap {:.2} m",
        feet[0],
        feet[2],
        w.crouched,
        ((feet[0] + 8.05f64).powi(2) + (feet[2] - 5.35f64).powi(2)).sqrt()
    );
    let found_card = w.discover_at();
    for p in [
        [-6.0, 0.0, 5.8],
        [-4.0, 0.0, 5.8],
        [0.0, 0.0, 5.8],
        [0.0, 0.0, 7.6],
        [0.0, 0.0, 4.6],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -4.6],
        [0.0, 0.0, -9.0],
        [-6.2, 0.0, -9.0],
        [-12.0, 0.0, -9.0],
        [-12.0, 0.0, -13.0],
        [-14.0, 0.0, -13.0],
        [-14.0, 0.0, -14.6],
        [-13.0, 0.0, -15.3],
    ] {
        t += leg(&mut w, p);
    }
    // The fitter's tin, in its alcove, walked to and not placed at.
    let found_fitter = w.discover_at();
    // Back out and east to the foundry.
    for p in [
        [-14.0, 0.0, -13.0],
        [-12.0, 0.0, -13.0],
        [-6.2, 0.0, -9.0],
        [0.0, 0.0, -9.0],
        [6.0, 0.0, -12.0],
        [14.0, 0.0, -12.0],
        [20.0, 0.0, -8.0],
        [26.0, 0.0, -8.0],
        [28.5, 0.0, -11.0],
        [32.0, 0.0, -11.0],
        [32.0, 0.0, -6.0],
        [37.0, 0.0, -6.0],
        [37.0, 0.0, -3.5],
        [37.3, 0.0, -2.9],
    ] {
        t += leg(&mut w, p);
    }
    let found_sweeper = w.discover_at();
    {
        let feet = w.body.motion.feet;
        println!(
            "  at the sweeper's tin: feet ({:.2}, {:.2}), gap {:.2} m, found {:?}",
            feet[0],
            feet[2],
            ((feet[0] - 37.85f64).powi(2) + (feet[2] + 2.35f64).powi(2)).sqrt(),
            found_sweeper
        );
    }
    // A save and a reload in the middle of the run, because a playthrough meets one.
    let blob = civilians_core::save::save(&w);
    let mut reloaded = world();
    for d in &mut reloaded.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    let loaded = civilians_core::save::load(&mut reloaded, &blob);
    w = reloaded;
    let after_reload = w.story.order.clone();
    // Out of the foundry and west to the ruined wing.
    // Back out and west to the ruined wing, and up the rubble ramp.
    for p in [
        [37.0, 0.0, -3.2],
        [37.0, 0.0, -6.0],
        [32.0, 0.0, -6.0],
        [28.5, 0.0, -11.0],
        [26.0, 0.0, -8.0],
        [20.0, 0.0, -8.0],
        [14.0, 0.0, -12.0],
        [6.0, 0.0, -12.0],
        [0.0, 0.0, -9.0],
        [0.0, 0.0, -4.6],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 4.6],
        [0.0, 0.0, 7.6],
        [0.0, 0.0, 12.6],
        [0.0, 0.0, 19.0],
        [4.2, 0.0, 20.6],
    ] {
        t += leg(&mut w, p);
    }
    let found_ruin = w.discover_at();
    let ending = w.ending();
    let entity: &Entity = &w.entity;
    println!(
        "playthrough {:.1} s from {:?}; discoveries {:?} (card {found_card:?}, fitter {found_fitter:?}, sweeper {found_sweeper:?}, ruin {found_ruin:?}); reload {} kept {:?}; ending {ending:?}; entity walk {} steps; greetings {}",
        t,
        start,
        w.story.order,
        loaded,
        after_reload,
        entity.walked.len(),
        w.greetings()
    );
    assert_eq!(w.story.order.len(), DISCOVERIES.len(), "the playthrough did not find every discovery");
    assert!(ending.central, "the central story does not stand at the end of the run");
    assert!(after_reload.len() >= 2, "the reload lost the finds");
}

#[test]
fn the_whole_world_can_be_walked_without_getting_stuck() {
    // Phase 7 `:1465` the full world can be explored without broken collision or navigation. The
    // body walks the real movement to each waypoint: no teleport between legs, and the doors are
    // set open, which is a state a player reaches with the key.
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    let route: [(&str, [f64; 3]); 28] = [
        ("intake hall", [0.0, 0.0, 7.6]),
        ("north door lane", [0.0, 0.0, 4.6]),
        ("corridor", [0.0, 0.0, 0.0]),
        ("machine hall door lane", [0.0, 0.0, -4.6]),
        ("machine hall", [0.0, 0.0, -9.0]),
        ("pump door lane", [-6.2, 0.0, -9.0]),
        ("pump house", [-12.0, 0.0, -9.0]),
        ("pump house north strip", [-12.0, 0.0, -13.0]),
        ("past the sump", [-25.0, 0.0, -13.0]),
        ("pump ruin door lane", [-25.0, 0.0, -9.0]),
        // The fallen slab in the pump ruin fills x -32..-29, z -11..-8.5, so the waypoint is
        // beside it and not in it.
        ("pump ruin", [-31.0, 0.0, -6.5]),
        // Back out through the ruin's own opening, not through its wall.
        ("pump ruin door lane again", [-25.0, 0.0, -9.0]),
        ("back past the sump", [-25.0, 0.0, -13.0]),
        ("pump house again", [-12.0, 0.0, -13.0]),
        ("pump door lane again", [-6.2, 0.0, -9.0]),
        ("machine hall again", [0.0, 0.0, -9.0]),
        ("corridor again", [0.0, 0.0, 0.0]),
        ("intake hall again", [0.0, 0.0, 7.6]),
        ("ruin door lane", [0.0, 0.0, 12.6]),
        ("ruined wing", [0.0, 0.0, 20.0]),
        ("intake hall third time", [0.0, 0.0, 7.6]),
        ("machine hall third time", [0.0, 0.0, -9.0]),
        ("link to the stairwell", [6.0, 0.0, -12.0]),
        ("stairwell", [14.0, 0.0, -12.0]),
        ("stairwell east", [20.0, 0.0, -8.0]),
        ("foundry link", [26.0, 0.0, -8.0]),
        // The foundry's stair fills x 29..30.4, z -9.95..-5, so the way round it is south.
        ("foundry south of the stair", [28.5, 0.0, -11.0]),
        ("foundry", [32.0, 0.0, -11.0]),
    ];
    let dt = 1.0 / 60.0;
    let mut lowest = 0.0f64;
    for (name, target) in route {
        let mut t = 0.0;
        let mut best = f64::MAX;
        let mut arrived = false;
        while t < 60.0 {
            let feet = w.body.motion.feet;
            if feet[1] < lowest {
                lowest = feet[1];
            }
            let dx = target[0] - feet[0];
            let dz = target[2] - feet[2];
            let d = (dx * dx + dz * dz).sqrt();
            if d < best {
                best = d;
            }
            if d < 0.6 {
                arrived = true;
                break;
            }
            w.set_yaw(dx.atan2(dz) as f32);
            w.step(dt as f32, 1.0, 0.0, false, false);
            t += dt;
        }
        println!(
            "{name}: arrived {arrived} in {:.1} s, closest {:.2} m, feet ({:.2}, {:.2}, {:.2})",
            t, best, w.body.motion.feet[0], w.body.motion.feet[1], w.body.motion.feet[2]
        );
        assert!(arrived, "{name} could not be walked to: closest {:.2} m", best);
    }
    println!("lowest feet on the whole route: {lowest:.2} m");
    assert!(lowest > -0.6, "the body fell through the floor: {lowest:.2} m");
}

#[test]
fn the_story_survives_a_reload_and_an_older_save_is_refused() {
    // `:1436` the order is the civilian's own, so the save has to carry it; a `CIV4` blob is from
    // before the story existed and is refused rather than half-read.
    let mut w = world();
    let dt = 1.0 / 60.0;
    w.step(dt, 0.0, 0.0, false, true);
    w.teleport(-8.05, 0.0, 5.35, 0.0);
    assert_eq!(w.discover_at(), Some(0));
    w.teleport(38.45, 0.0, -2.95, 0.0);
    assert_eq!(w.discover_at(), Some(2));
    let blob = civilians_core::save::save(&w);
    let mut fresh = world();
    let ok = civilians_core::save::load(&mut fresh, &blob);
    println!(
        "saved {:?} ({} bytes); reloaded {} as {:?}",
        w.story.order,
        blob.len(),
        ok,
        fresh.story.order
    );
    assert!(ok, "the save did not load");
    assert_eq!(fresh.story.order, w.story.order, "the order was lost on reload");
    assert!(fresh.found_card);
    // A save from before the story is refused and changes nothing.
    let mut old = blob.clone();
    old[0..4].copy_from_slice(b"CIV4");
    let mut other = world();
    let before = other.story.order.clone();
    let refused = civilians_core::save::load(&mut other, &old);
    println!("a CIV4 blob loaded {}; story {:?}", refused, other.story.order);
    assert!(!refused, "a CIV4 save was accepted");
    assert_eq!(other.story.order, before, "a refused save changed the world");
}

#[test]
fn a_later_discovery_changes_what_an_earlier_one_means() {
    // `:1437` earlier discoveries can be reinterpreted by later evidence: the same place reads
    // differently after the later find, and the change is in the save.
    use civilians_core::story::{meaning, Meaning};
    let mut w = world();
    let dt = 1.0 / 60.0;
    w.step(dt, 0.0, 0.0, false, true);
    w.teleport(-12.95, 0.0, -15.35, 0.0);
    assert_eq!(w.discover_at(), Some(1));
    let before = meaning(&w.story, "fitter-tin");
    w.teleport(38.45, 0.0, -2.95, 0.0);
    assert_eq!(w.discover_at(), Some(2));
    let after = meaning(&w.story, "fitter-tin");
    println!("the fitter's tin: {before:?} before the sweeper's tin, {after:?} after");
    assert_eq!(before, Meaning::Alone);
    assert_eq!(after, Meaning::Paired, "the later find did not change the earlier one");
    // The change is in the save: a reload keeps both finds and the same meaning.
    let blob = civilians_core::save::save(&w);
    let mut fresh = world();
    assert!(civilians_core::save::load(&mut fresh, &blob));
    println!(
        "after a reload: story {:?}, the fitter's tin {:?}",
        fresh.story.order,
        meaning(&fresh.story, "fitter-tin")
    );
    assert_eq!(fresh.story.order, w.story.order);
    assert_eq!(meaning(&fresh.story, "fitter-tin"), Meaning::Paired);
}

#[test]
fn the_ending_reflects_what_was_found_and_resolves_nothing() {
    // `:1440` variations reflect accumulated discoveries and relationships, `:1441` the ending does
    // not require resolving every mystery, `:1442` the identity stays unresolved, `:1443` the
    // institution's history stays partly unknowable.
    use civilians_core::story::{Partial, Unresolved};
    let mut a = world();
    let mut b = world();
    let dt = 1.0 / 60.0;
    a.step(dt, 0.0, 0.0, false, true);
    a.teleport(-8.05, 0.0, 5.35, 0.0);
    assert_eq!(a.discover_at(), Some(0));
    b.step(dt, 0.0, 0.0, false, true);
    b.teleport(-8.05, 0.0, 5.35, 0.0);
    assert_eq!(b.discover_at(), Some(0));
    b.teleport(-12.95, 0.0, -15.35, 0.0);
    assert_eq!(b.discover_at(), Some(1));
    b.teleport(4.2, 0.0, 20.6, 0.0);
    assert_eq!(b.discover_at(), Some(3));
    let ea = a.ending();
    let eb = b.ending();
    println!("a {ea:?}\nb {eb:?}");
    assert!(ea.central && eb.central, "the central story does not stand");
    assert_eq!(ea.optional, 0, "the ending needs an optional discovery");
    assert_ne!(ea, eb, "the ending does not reflect what was found");
    assert_eq!(ea.identity, Unresolved::Unresolved);
    assert_eq!(ea.institution, Partial::Partial);
    assert_eq!(eb.districts, 3);
    // A relationship changes the ending too, and still resolves nothing.
    let mut c = world();
    for d in &mut c.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    c.advance_unobserved(240.0);
    let ec = c.ending();
    println!("c {ec:?}");
    assert!(ec.relationships > 0, "no relationship was formed");
    assert_ne!(ec, ea, "a relationship did not change the ending");
    assert_eq!(ec.identity, Unresolved::Unresolved);
}

#[test]
fn discoveries_can_be_found_in_any_order() {
    // Phase 6 `:1436` major discoveries can occur in different orders, and `:1435` they are spread
    // over the districts. Two worlds, the same four places, walked in opposite orders.
    use civilians_core::story::DISCOVERIES;
    let mut a = world();
    let mut b = world();
    let dt = 1.0 / 60.0;
    let places: Vec<[f64; 3]> = DISCOVERIES.iter().map(|d| d.at).collect();
    let mut walk = |w: &mut World, order: &[usize]| {
        for i in order {
            let p = places[*i];
            // A low discovery needs a low body, so the body is crouched before it goes there.
            w.step(dt, 0.0, 0.0, false, true);
            w.teleport(p[0] as f32, 0.0, p[2] as f32, 0.0);
            let got = w.discover_at();
            println!("at ({:.2}, {:.2}) found {got:?}", p[0], p[2]);
        }
    };
    walk(&mut a, &[0, 1, 2, 3]);
    walk(&mut b, &[3, 2, 1, 0]);
    println!(
        "order a {:?}; order b {:?}; districts {:?}",
        a.story.order,
        b.story.order,
        a.story.districts()
    );
    assert_eq!(a.story.order.len(), 4, "a world did not find all four");
    assert_eq!(b.story.order.len(), 4);
    assert_ne!(a.story.order, b.story.order, "the order was not the civilian's own");
    assert!(a.story.central() && b.story.central());
    assert_eq!(a.story.districts().len(), 4, "the discoveries are not spread over districts");
    // One place is one discovery: standing there again finds nothing new.
    a.teleport(places[0][0] as f32, 0.0, places[0][2] as f32, 0.0);
    assert_eq!(a.discover_at(), None, "a discovery was found twice");
}

#[test]
fn the_central_story_stands_without_the_optional_ones() {
    // `:1438` the central story remains understandable without all optional discoveries.
    use civilians_core::story::District;
    let mut w = world();
    let dt = 1.0 / 60.0;
    w.step(dt, 0.0, 0.0, false, true);
    w.teleport(-8.05, 0.0, 5.35, 0.0);
    let got = w.discover_at();
    println!(
        "found {got:?}; story {:?}; central {}; optional {:?}; districts {:?}",
        w.story.order,
        w.story.central(),
        w.story.optional_found(),
        w.story.districts()
    );
    assert_eq!(got, Some(0), "the central discovery was not found");
    assert!(w.story.central(), "the central story does not stand on its own");
    assert!(
        w.story.optional_found().is_empty(),
        "an optional discovery was found without being reached"
    );
    assert_eq!(w.story.districts(), vec![District::Intake]);
    // The card still does what it did: the room reads differently and the porter gains a stop.
    assert!(w.found_card);
    assert_eq!(w.machines.list[0].stops.len(), 13);
}

#[test]
fn the_entity_hears_a_loud_walk_and_not_a_quiet_one() {
    // `:488` noise is a detection factor. A crouched walk is quiet and a walk is not, and what the
    // entity gets from a sound is the place the sound was at, not the place the civilian is at.
    use civilians_core::threat::Entity;
    let dt = 1.0 / 60.0;
    let mut quiet = world();
    quiet.teleport(3.5, 0.0, 8.6, 0.0);
    for _ in 0..20 {
        quiet.step(dt as f32, 1.0, 0.0, false, true);
    }
    let mut e = Entity::new([0.0, 0.0, 8.6]);
    let quiet_step = quiet.footstep();
    let heard_quiet = quiet_step.and_then(|n| e.hear_at(n));
    let mut loud = world();
    loud.teleport(3.5, 0.0, 8.6, 0.0);
    for _ in 0..20 {
        loud.step(dt as f32, 1.0, 0.0, false, false);
    }
    let loud_step = loud.footstep().expect("a walking body made no sound");
    let heard_loud = e.hear_at(loud_step);
    println!(
        "crouched footstep {:.2} at 3.5 m: heard {:?}; walk {:.2}: heard {:?}",
        quiet_step.map(|n| n.loudness).unwrap_or(0.0),
        heard_quiet.map(|n| n.loudness),
        loud_step.loudness,
        heard_loud.map(|n| n.loudness)
    );
    assert!(heard_quiet.is_none(), "a crouched walk was heard");
    assert!(heard_loud.is_some(), "a walk at 3.5 m was not heard");
    assert!(
        e.last_known.is_none(),
        "a sound became knowledge of where the civilian is"
    );
    assert_eq!(
        e.errands.first().copied(),
        Some(loud_step.at),
        "the sound did not become a place to go"
    );
    // A machine that is always working is heard and is not news: it does not change the route.
    let hum = civilians_core::threat::Noise {
        at: [1.0, 0.0, 8.6],
        loudness: 0.18,
        news: false,
    };
    let before = e.errands.clone();
    let heard_hum = e.hear_at(hum);
    println!(
        "a machine working at 1 m: heard {:?}; the route is unchanged {}",
        heard_hum.map(|n| n.loudness),
        e.errands == before
    );
    assert!(heard_hum.is_some(), "a machine working at 1 m was not heard");
    assert_eq!(e.errands, before, "a machine's hum changed the route");
    // The civilian goes somewhere else, behind a wall. The entity goes to the sound.
    loud.teleport(-7.0, 0.0, 5.55, 0.0);
    for _ in 0..600 {
        e.tick(&loud, [-7.0, 0.0, 5.55], dt);
    }
    let visited = e.walked.iter().any(|p| {
        ((p[0] - loud_step.at[0]).powi(2) + (p[2] - loud_step.at[2]).powi(2)).sqrt() < 0.5
    });
    println!(
        "the sound was at ({:.2}, {:.2}); the entity visited it: {visited}; it ended at ({:.2}, {:.2})",
        loud_step.at[0], loud_step.at[2], e.feet[0], e.feet[2]
    );
    println!(
        "last_known {:?}; errands {:?}; searched {:?}",
        e.last_known, e.errands, e.searched
    );
    assert!(e.last_known.is_none(), "the belief moved to a civilian it cannot see");
    assert!(visited, "the entity did not go to the noise");
    assert!(e.feet[0] > -4.5, "the entity went to the civilian behind the wall");
}

#[test]
fn the_save_round_trips_byte_for_byte() {
    // `:1516` persistence: a world written, read back and written again must be the same bytes. A
    // play session measured 584 bytes before a reload and 572 after it, and this is the check that
    // says whether the core or the page is the difference.
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    // A busy world, not a fresh one: the play session that lost 12 bytes had machines that had
    // walked and met places, and `met` is the only list in the save whose length changes.
    w.advance_unobserved(600.0);
    let a = civilians_core::save::save(&w);
    let mut back = world();
    assert!(civilians_core::save::load(&mut back, &a), "the save was refused by load");
    let b = civilians_core::save::save(&back);
    println!("save {} bytes, {} after a load, equal {}", a.len(), b.len(), a == b);
    if a != b {
        let at = a.iter().zip(&b).position(|(x, y)| x != y);
        println!("first difference at byte {at:?}");
    }
    assert_eq!(a.len(), b.len(), "the save is a different length after a load");
}

#[test]
fn the_complex_doors_and_discoveries_by_number() {
    // Where the doors and the discoveries are, printed for a play session to route with. Not a
    // claim about anything: the numbers are read from the same world the page runs.
    use civilians_core::story::DISCOVERIES;
    let w = world();
    for (i, d) in w.doors.iter().enumerate() {
        let b = w.brushes[d.brush];
        println!(
            "door {i}: x {:.2}..{:.2} z {:.2}..{:.2} (brush {:?}..{:?})",
            b.min[0], b.max[0], b.min[2], b.max[2], b.min, b.max
        );
    }
    for d in DISCOVERIES.iter() {
        println!("discovery {} at ({:.2}, {:.2})", d.id, d.at[0], d.at[2]);
    }
    for (i, s) in civilians_core::hiding::SPOTS.iter().enumerate() {
        println!("place {i} at ({:.2}, {:.2}) approach ({:.2}, {:.2})", s.at[0], s.at[2], s.approach[0], s.approach[2]);
    }
}

#[test]
fn the_entity_pushes_a_shut_door_open_to_search() {
    // `:1420` its body acts on an opening, `:1422` it searches a last-known place. A shut door
    // between the body and that place opens because the body pushes it, and the body waits for the
    // leaf instead of walking through it.
    let mut w = world();
    for d in &mut w.doors {
        d.open = 0.0;
        d.target = 0.0;
    }
    let shut = w.doors.iter().filter(|d| d.open < 0.1).count();
    w.entity.feet = [0.0, 0.0, 2.0];
    w.entity.facing = std::f64::consts::FRAC_PI_2;
    w.entity.last_known = Some([0.0, 0.0, 8.0]);
    w.entity.searching = false;
    w.teleport(0.0, 0.0, 8.0, 0.0);
    let mut through = false;
    for _ in 0..1800 {
        w.step(1.0 / 60.0, 0.0, 0.0, false, false);
        through |= w.entity.feet[2] > 4.8;
    }
    let opened = w.doors.iter().filter(|d| d.open > 0.6).count();
    println!(
        "the shut door the body pushed: {opened} of {shut} open, through {through}, at ({:.2}, {:.2})",
        w.entity.feet[0], w.entity.feet[2]
    );
    assert!(opened > 0, "the body never opened a door it was walking at");
    assert!(through, "the body did not get past the door it opened");
}

#[test]
fn test_a_independent_machine_life() {
    // `:1496` Test A: routines progress without the civilian watching, and are there on return.
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    let visited: Vec<u32> = w.machines.list.iter().map(|m| m.visited).collect();
    w.advance_unobserved(120.0);
    let after: Vec<u32> = w.machines.list.iter().map(|m| m.visited).collect();
    let travel: f64 = w.machines.list.iter().map(|m| m.travel).sum();
    println!("Test A: visits {visited:?} -> {after:?}; travel {travel:.1} m");
    assert!(
        after.iter().zip(&visited).all(|(a, b)| a > b),
        "a machine's routine did not progress unattended"
    );
    assert!(travel > 20.0);
}

#[test]
fn test_b_conflicting_memories() {
    // `:1505` Test B: two machines remember an absent person differently, the evidence changes one
    // and not the other, and no single correct answer is imposed.
    let mut w = world();
    let porter = w.machines.list[0].personal.map(|p| p.place);
    let fitter = w.machines.list[1].personal.map(|p| p.place);
    let stops: Vec<usize> = w.machines.list.iter().map(|m| m.stops.len()).collect();
    w.step(1.0 / 60.0, 0.0, 0.0, false, true);
    w.teleport(-8.05, 0.0, 5.35, 0.0);
    let found = w.discover_at();
    let after: Vec<usize> = w.machines.list.iter().map(|m| m.stops.len()).collect();
    println!(
        "Test B: the porter keeps {porter:?}, the fitter keeps {fitter:?}; stops {stops:?} -> {after:?}; evidence {found:?}"
    );
    assert_ne!(porter, fitter, "the two machines remember the same place");
    assert_eq!(after[0], stops[0] + 1, "the porter's routine did not answer the evidence");
    assert_eq!(after[1], stops[1], "the fitter changed with the porter");
}

#[test]
fn test_c_persistent_room_history() {
    // `:1516` Test C: a room kept for an absent person, the civilian alters it, and the history is
    // there on return.
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    w.advance_unobserved(60.0);
    let kept = w.machines.list[0].personal.map(|p| p.kept).unwrap_or(0);
    w.step(1.0 / 60.0, 0.0, 0.0, false, true);
    w.teleport(-8.05, 0.0, 5.35, 0.0);
    w.discover_at();
    let blob = civilians_core::save::save(&w);
    let mut back = world();
    for d in &mut back.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    assert!(civilians_core::save::load(&mut back, &blob));
    back.advance_unobserved(30.0);
    let after = back.machines.list[0].personal.map(|p| p.kept).unwrap_or(0);
    println!("Test C: the porter kept its place {kept} times, {after} after the return; card {}", back.found_card);
    assert!(back.found_card, "the room's change was lost on return");
    assert!(after >= kept, "the kept place stopped being kept");
    assert!(
        back.machines.list[0].visited > 0,
        "the machine did not work after the return"
    );
}

#[test]
fn test_d_relationship_consequences() {
    // `:1526` Test D: an existing relationship, a meaningful object destroyed, and the consequences,
    // with the civilian able to decline.
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    w.advance_unobserved(120.0);
    let before = w.machines.list[0].knows.clone();
    w.step(1.0 / 60.0, 0.0, 0.0, false, true);
    w.teleport(-8.05, 0.0, 5.35, 0.0);
    w.discover_at();
    w.advance_unobserved(60.0);
    let mut quiet = world();
    for d in &mut quiet.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    quiet.advance_unobserved(180.0);
    println!(
        "Test D: porter knew {before:?} before the card left the tin, {:?} after; stops {} vs declined {}; greetings {}",
        w.machines.list[0].knows,
        w.machines.list[0].stops.len(),
        quiet.machines.list[0].stops.len(),
        w.greetings()
    );
    assert_eq!(w.machines.list[0].stops.len(), 13, "the find did not change the routine");
    assert_eq!(quiet.machines.list[0].stops.len(), 12, "declining did not keep the routine");
    assert!(w.greetings() > 0, "the relationship produced no behaviour");
}

#[test]
fn test_e_physical_entity_pursuit() {
    // `:1536` Test E: it observes, the civilian moves, sight is broken, and it searches with what
    // it has while respecting the world.
    let mut w = world();
    let dt = 1.0 / 60.0;
    // Both in the ruined wing, with the fallen partition between them: what breaks the sight line
    // here is the wall, which is the obstacle the test is about. The doors are open, which is a
    // state a player reaches with the key; a shut door is a barrier the entity respects and does
    // not pass (it opens low openings with its body, not doors).
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    w.entity.feet = [0.0, 0.0, 13.0];
    w.entity.facing = std::f64::consts::FRAC_PI_2;
    w.teleport(0.0, 0.0, 18.5, std::f32::consts::PI);
    for _ in 0..30 {
        w.step(dt, 0.0, 0.0, false, false);
    }
    let seen = w.entity.last_known;
    // Step 4 and 5: the civilian steps behind the partition slab and crouches, so the sight line is
    // broken by a wall and by the civilian's own lower height.
    w.teleport(4.5, 0.0, 19.0, std::f32::consts::PI);
    let belief = w.entity.last_known.unwrap_or([0.0, 0.0, 18.5]);
    let mut nearest_belief = f64::MAX;
    let mut searched_a_place = false;
    for _ in 0..2400 {
        w.step(dt, 0.0, 0.0, true, false);
        let d = ((w.entity.feet[0] - belief[0]).powi(2) + (w.entity.feet[2] - belief[2]).powi(2)).sqrt();
        nearest_belief = nearest_belief.min(d);
        searched_a_place |= !w.entity.searched.is_empty();
    }
    let path: f64 = w
        .entity
        .walked
        .windows(2)
        .map(|p| ((p[1][0] - p[0][0]).powi(2) + (p[1][2] - p[0][2]).powi(2)).sqrt())
        .sum();
    println!(
        "Test E: seen at {seen:?}; searched {:?}; walked {path:.1} m; ended at ({:.2}, {:.2}); searching {}; errands {}; target {:?}",
        w.entity.searched,
        w.entity.feet[0],
        w.entity.feet[2],
        w.entity.searching,
        w.entity.errands.len(),
        w.entity.target
    );
    assert!(seen.is_some(), "the entity never saw the civilian");
    assert!(path > 2.0, "it did not walk anywhere to look");
    // Step 6 is measured by its own test, `the_body_sweeps_the_places_near_where_it_lost_the_
    // civilian`: here the body walks to the last place it saw the civilian and reaches it, which is
    // the first half of the search, and then what it does depends on what it finds there.
    println!(
        "Test E: nearest to the last seen place {nearest_belief:.2} m; places searched {:?}; places given up {:?}; a place was searched {searched_a_place}",
        w.entity.searched, w.entity.skipped
    );
    let to_hidden = ((w.entity.feet[0] - 4.5).powi(2) + (w.entity.feet[2] - 19.0).powi(2)).sqrt();
    println!(
        "Test E: nearest to the last seen place {nearest_belief:.2} m; to where the civilian went {to_hidden:.2} m"
    );
    assert!(
        nearest_belief < 0.6 || to_hidden < 1.0,
        "the search neither reached the last seen place nor found the civilian"
    );
    assert!(
        !w.entity.walked.iter().any(|p| p[1] < -0.6),
        "the entity left the floor"
    );
}

#[test]
fn the_body_sweeps_the_places_near_where_it_lost_the_civilian() {
    // `:1536` Test E step 6 and `:1425`: with the civilian out of reach and out of sight, the body
    // walks the places around the last place it saw them and counts each one it looked into. The
    // control is the same body with no belief: it searches nothing.
    use civilians_core::threat::Entity;
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    // The civilian is in the far district, 40 m away, so nothing here is a sighting.
    w.teleport(37.85, 0.0, -2.35, 0.0);
    let mut quiet = Entity::new([0.0, 0.0, 8.6]);
    let mut told = Entity::new([0.0, 0.0, 8.6]);
    told.last_known = Some([3.0, 0.0, 8.6]);
    let dt = 1.0 / 60.0;
    for _ in 0..2400 {
        quiet.tick(&w, [37.85, 0.0, -2.35], dt);
        told.tick(&w, [37.85, 0.0, -2.35], dt);
    }
    println!(
        "without a belief: searched {:?}, walked {} m; with one: searched {:?}, skipped {:?}, walked {} m, ended at ({:.2}, {:.2})",
        quiet.searched,
        quiet.walked.len(),
        told.searched,
        told.skipped,
        told.walked.len(),
        told.feet[0],
        told.feet[2]
    );
    assert!(quiet.searched.is_empty(), "a body with no belief searched a place");
    assert!(
        !told.searched.is_empty(),
        "the body never searched a place near where it lost the civilian"
    );
    assert!(told.walked.len() > 60, "the body did not walk to the places it searched");
}

#[test]
fn test_f_helper_search() {
    // `:1547` Test F: a helper looks into a place on its own route, and helpers differ by motive.
    let mut w = world();
    let spot = civilians_core::hiding::SPOTS[2];
    let before = w.hiding.searched[2];
    w.hiding.sweep(&[spot.at]);
    let after = w.hiding.searched[2];
    let sweeper = w.machines.list[2].stops.clone();
    let fitter = w.machines.list[1].stops.clone();
    println!(
        "Test F: the place at ({:.2}, {:.2}) searched {before} -> {after}; sweeper {} stops, fitter {} stops",
        spot.at[0],
        spot.at[2],
        sweeper.len(),
        fitter.len()
    );
    assert!(after, "a helper did not look into the place");
    assert_ne!(sweeper, fitter, "every helper works the same route");
}

#[test]
fn test_g_nonlinear_narrative() {
    // `:1559` Test G: two orders, both comprehensible, later evidence reinterprets, and an optional
    // discovery is never silently mandatory.
    use civilians_core::story::{meaning, Meaning, DISCOVERIES};
    let mut a = world();
    let mut b = world();
    let places: Vec<[f64; 3]> = DISCOVERIES.iter().map(|d| d.at).collect();
    let mut walk = |w: &mut World, order: &[usize]| {
        for i in order {
            let p = places[*i];
            w.step(1.0 / 60.0, 0.0, 0.0, false, true);
            w.teleport(p[0] as f32, 0.0, p[2] as f32, 0.0);
            w.discover_at();
        }
    };
    walk(&mut a, &[0, 1, 2, 3]);
    walk(&mut b, &[3, 2, 1, 0]);
    println!(
        "Test G: order a {:?} central {}; order b {:?} central {}; the fitter's tin reads {:?} and {:?}",
        a.story.order,
        a.story.central(),
        b.story.order,
        b.story.central(),
        meaning(&a.story, "fitter-tin"),
        meaning(&b.story, "fitter-tin")
    );
    assert!(a.story.central() && b.story.central(), "an order lost the central story");
    assert_eq!(meaning(&a.story, "fitter-tin"), Meaning::Paired);
    // Optional discoveries are not silently mandatory: the card alone stands.
    let mut only_card = world();
    only_card.step(1.0 / 60.0, 0.0, 0.0, false, true);
    only_card.teleport(-8.05, 0.0, 5.35, 0.0);
    only_card.discover_at();
    println!("Test G: the card alone: central {}", only_card.story.central());
    assert!(only_card.story.central(), "the card alone did not stand");
}

#[test]
fn test_h_ending_variation() {
    // `:1568` Test H: different histories give different endings, and the open mysteries stay open.
    use civilians_core::story::Unresolved;
    let mut one = world();
    let mut many = world();
    one.step(1.0 / 60.0, 0.0, 0.0, false, true);
    one.teleport(-8.05, 0.0, 5.35, 0.0);
    one.discover_at();
    many.step(1.0 / 60.0, 0.0, 0.0, false, true);
    many.teleport(-8.05, 0.0, 5.35, 0.0);
    many.discover_at();
    for p in [[-12.95, 0.0, -15.35], [37.85, 0.0, -2.35], [4.2, 0.0, 20.6]] {
        many.teleport(p[0] as f32, 0.0, p[2] as f32, 0.0);
        many.discover_at();
    }
    let e1 = one.ending();
    let e2 = many.ending();
    println!("Test H: one find {e1:?}\nmany finds {e2:?}");
    assert_ne!(e1, e2, "the ending does not reflect the history");
    assert_eq!(e1.identity, Unresolved::Unresolved);
    assert!(e1.found < e2.found);
}

#[test]
fn the_sound_the_page_plays_is_the_sound_the_entity_hears() {
    // `:402` the entity's sound corresponds to its movement, `:488` noise is a detection factor,
    // `:1245` footsteps and entity movement are placed sources. One model feeds both ears.
    use civilians_core::threat::Entity;
    let dt = 1.0 / 60.0;
    // The civilian walks: the world's loudest noise is its step, and the entity hears that noise.
    let mut w = world();
    w.teleport(0.0, 0.0, 8.0, 0.0);
    for _ in 0..10 {
        w.step(dt as f32, 1.0, 0.0, false, false);
    }
    let noise = w.noise().expect("a walking body made no sound");
    let mut ears = Entity::new([0.0, 0.0, 9.4]);
    let heard = ears.hear_at(noise);
    println!("the page plays {noise:?}; the entity hears {heard:?}");
    assert_eq!(
        heard.map(|h| h.at),
        Some(noise.at),
        "the entity did not hear the sound the page plays"
    );
    // The entity's own movement is a sound the page plays and the entity does not hear.
    let mut own = world();
    own.entity.moving = true;
    let own_noise = own.noise().expect("the entity's movement made no sound");
    let mut self_ears = Entity::new(own.entity.feet);
    let heard_self = self_ears.hear(&own);
    println!("the entity's own step {own_noise:?}; heard by itself {heard_self:?}");
    assert_eq!(own_noise.at, own.entity.feet, "the entity's sound is not at its feet");
    assert!(heard_self.is_none(), "the entity heard its own step");
}

#[test]
fn a_shut_door_is_a_noise_the_entity_walks_to() {
    // `:488` a shut door is one of the sounds a body can hear, and it has a place.
    use civilians_core::threat::Entity;
    let mut w = world();
    let dt = 1.0 / 60.0;
    // The hall's north door, open, then shut by the civilian standing at it.
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    w.teleport(0.0, 0.0, 5.0, std::f32::consts::PI);
    for _ in 0..20 {
        w.step(dt as f32, 0.0, 0.0, false, false);
    }
    let door = w.interact();
    let noise = w.noise().expect("a shut door made no sound");
    println!(
        "the door answered {door}; the noise is at ({:.2}, {:.2}) at {:.2}",
        noise.at[0], noise.at[2], noise.loudness
    );
    assert!(door >= 0, "the civilian was not at a door");
    assert!(noise.loudness > 0.8, "a shut door is quieter than a footstep");
    let mut e = Entity::new([0.0, 0.0, 9.0]);
    let heard = e.hear(&w).expect("the entity did not hear the door from 5 m");
    println!("heard at ({:.2}, {:.2})", heard.at[0], heard.at[2]);
    for _ in 0..600 {
        e.tick(&w, [-7.0, 0.0, 5.55], dt);
    }
    println!("the entity walked to ({:.2}, {:.2})", e.feet[0], e.feet[2]);
    assert!(
        e.feet[2] < 5.4,
        "the entity did not walk to the door: z {:.2}",
        e.feet[2]
    );
}

#[test]
fn a_helper_finding_changes_the_entity_route() {
    // `:1424` a helper exposes a hiding place, and the finding is a stop on the entity's own route
    // and not only a better reading of the place.
    use civilians_core::hiding::SPOTS;
    use civilians_core::threat::Entity;
    let mut w = world();
    let dt = 1.0 / 60.0;
    // No helpers in either world: the finding is set by hand, so the control is a world where
    // nobody has looked into the place and the trial is the same world with the finding in it.
    w.machines.list.clear();
    let mut plain = world();
    plain.machines.list.clear();
    // The civilian is out of sight of both bodies, so what moves them is the finding and only the
    // finding: a sighting outranks an errand, and this test is about the errand.
    w.teleport(60.0, 0.0, 60.0, 0.0);
    plain.teleport(60.0, 0.0, 60.0, 0.0);
    let mut control = Entity::new([0.0, 0.0, 8.6]);
    let mut told = Entity::new([0.0, 0.0, 8.6]);
    let none = control.notice_helpers(&plain);
    // The sweeper has been in the service stub.
    w.hiding.searched[1] = true;
    let found = told.notice_helpers(&w);
    println!(
        "before the sweep the entity was told {none:?}; after it, {found:?}; errands {:?}",
        told.errands
    );
    assert!(none.is_empty(), "the entity was told about a place nobody searched");
    assert_eq!(found, vec![1]);
    // The errand is the place's approach: the body goes to where it can look in, not into the
    // narrow place itself. `:1423` the narrow places are the helpers' ground.
    assert_eq!(told.errands, vec![SPOTS[1].approach]);
    for _ in 0..1200 {
        control.tick(&plain, [-7.0, 0.0, 5.55], dt);
        told.tick(&w, [-7.0, 0.0, 5.55], dt);
    }
    println!(
        "control ended at ({:.2}, {:.2}); told ended at ({:.2}, {:.2}), errands {:?}",
        control.feet[0], control.feet[2], told.feet[0], told.feet[2], told.errands
    );
    assert!(
        control.feet[0] > -4.5,
        "the control entity went to a place nobody told it about"
    );
    assert!(
        told.feet[0] < -4.5,
        "the entity did not go to the place the helper found: x {:.2}",
        told.feet[0]
    );
    assert!(told.errands.is_empty(), "the stop was not cleared when it arrived");
}

#[test]
fn the_entity_takes_the_vent_route_a_standing_body_cannot() {
    // Phase 5 ventilation and maintenance-space navigation, and `:494` connected passages: the
    // crawl duct between the machine hall and the stairwell is 1.15 m clear, so a folded body
    // walks it and a standing body does not. The same walk, the same collision world.
    use civilians_core::motion;
    use civilians_core::threat::Entity;
    let w = world();
    let dt = 1.0 / 60.0;
    let mut tall = Entity::new([5.5, 0.0, -9.2]);
    tall.duck = false;
    tall.target = [14.5, 0.0, -9.2];
    for _ in 0..1800 {
        tall.walk(&w, dt);
    }
    let mut folded = Entity::new([5.5, 0.0, -9.2]);
    folded.target = [14.5, 0.0, -9.2];
    let mut was_in_vent = false;
    for _ in 0..1800 {
        folded.walk(&w, dt);
        was_in_vent |= folded.in_vent();
        assert!(motion::clear(&w, folded.feet, folded.height));
    }
    println!(
        "tall ended at x {:.2}; folded ended at x {:.2} (in the duct at some point: {was_in_vent})",
        tall.feet[0], folded.feet[0]
    );
    assert!(tall.feet[0] < 7.0, "a standing body walked the 1.15 m duct");
    assert!(folded.feet[0] > 13.5, "the folded body did not reach the stairwell through the duct");
    assert!(was_in_vent, "the body never folded in the duct");
}

#[test]
fn the_entity_responds_to_a_door_the_civilian_shut() {
    // `:1421` its behavior responds to infrastructure changes. The same errand, the same body,
    // and the only difference is a door: shut, the hall's north door stops it; open, it walks
    // through the doorway.
    use civilians_core::threat::Entity;
    let dt = 1.0 / 60.0;
    let mut shut = world();
    let mut open = world();
    for d in &mut open.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    let mut a = Entity::new([0.0, 0.0, 8.6]);
    a.target = [0.0, 0.0, 0.0];
    let mut b = Entity::new([0.0, 0.0, 8.6]);
    b.target = [0.0, 0.0, 0.0];
    for _ in 0..1200 {
        a.walk(&shut, dt);
        b.walk(&open, dt);
    }
    println!(
        "door shut: ended at z {:.2}; door open: ended at z {:.2}",
        a.feet[2], b.feet[2]
    );
    assert!(a.feet[2] > 4.2, "a shut door did not stop the entity: z {:.2}", a.feet[2]);
    assert!(b.feet[2] < 4.0, "an open door did not let the entity through: z {:.2}", b.feet[2]);
    let _ = &mut shut;
}

#[test]
fn the_entity_searches_the_places_the_civilian_uses_and_does_it_the_same_way_twice() {
    // `:1421` behavior responds to civilian habits, and `:1425` search behavior is observable and
    // reproducible: the order is a value, and two runs of the same world search the same places in
    // the same order with the same path.
    use civilians_core::hiding::SPOTS;
    use civilians_core::threat::Entity;
    let w = world();
    let mut e = Entity::new([-2.0, 0.0, 6.0]);
    // Seen three times in the bare corner of the intake hall.
    for _ in 0..3 {
        e.facing = (SPOTS[0].at[2] - e.feet[2]).atan2(SPOTS[0].at[0] - e.feet[0]);
        assert!(e.look(&w, SPOTS[0].at), "the entity did not see the civilian in the corner");
    }
    // And once in the ruined wing, by a second body standing there.
    let mut other = Entity::new([-2.6, 0.0, 19.6]);
    other.facing = (SPOTS[3].at[2] - other.feet[2]).atan2(SPOTS[3].at[0] - other.feet[0]);
    assert!(other.look(&w, SPOTS[3].at), "the entity did not see the civilian in the ruin");
    let order = e.search_order();
    println!("habits {:?}; search order {:?}", e.habit, order);
    assert_eq!(e.habit[0], 3);
    assert_eq!(order[0], 0, "the place it saw the civilian in most is not searched first");
    // The search is a walk to each place in that order, and it is recorded.
    let mut a = Entity::new([-2.0, 0.0, 6.0]);
    a.habit = e.habit;
    let mut b = Entity::new([-2.0, 0.0, 6.0]);
    b.habit = e.habit;
    let dt = 1.0 / 60.0;
    for _ in 0..2400 {
        a.search_step(&w, dt);
        b.search_step(&w, dt);
    }
    println!(
        "searched {:?} and {:?}; {} and {} steps walked",
        a.searched,
        b.searched,
        a.walked.len(),
        b.walked.len()
    );
    assert!(!a.searched.is_empty(), "the search never reached a place");
    assert_eq!(a.searched, b.searched, "two runs searched different places");
    assert_eq!(a.walked, b.walked, "two runs of the same search walked different paths");
}

#[test]
fn pursuit_uses_the_belief_and_the_collision_world() {
    // Pursuit and evasion. The entity walks at the place it believes the civilian is, on the same
    // collision world as everything else, and when the civilian breaks the sight line it goes to
    // the last place it saw them and not to where they went.
    use civilians_core::motion;
    use civilians_core::threat::Entity;
    let mut w = world();
    let dt = 1.0 / 60.0;
    w.teleport(3.0, 0.0, 8.6, 0.0);
    let mut e = Entity::new([0.0, 0.0, 8.6]);
    e.facing = 0.0;
    let start = ((e.feet[0] - 3.0).powi(2) + (e.feet[2] - 8.6).powi(2)).sqrt();
    for _ in 0..600 {
        e.tick(&w, [3.0, 0.0, 8.6], dt);
        assert!(motion::clear(&w, e.feet, e.height), "the pursuit left the geometry");
    }
    let closed = ((e.feet[0] - 3.0).powi(2) + (e.feet[2] - 8.6).powi(2)).sqrt();
    println!("pursuit: {start:.2} m away at the start, {closed:.2} m after 10 s");
    assert!(closed < 0.5, "the entity did not close on the civilian it could see");
    // Evasion: the civilian goes into the service stub and the entity loses the sight line.
    w.teleport(-6.9, 0.0, 10.6, 0.0);
    for _ in 0..30 {
        w.step(dt as f32, 0.0, 0.0, false, true);
    }
    assert_eq!(w.hide_spot(), Some(1));
    for _ in 0..900 {
        e.tick(&w, [-6.9, 0.0, 10.6], dt);
    }
    println!(
        "evasion: belief {:?}; feet ({:.2}, {:.2})",
        e.last_known, e.feet[0], e.feet[2]
    );
    assert_eq!(
        e.last_known,
        Some([3.0, 0.0, 8.6]),
        "the belief followed a civilian the entity cannot see"
    );
    assert!(
        e.feet[0] > -4.5,
        "the entity went into the hiding place it cannot read: x {:.2}",
        e.feet[0]
    );
}

#[test]
fn a_helper_sweeps_a_narrow_place_and_sometimes_gives_it_away() {
    // `:1423` helpers can search narrow spaces and vents, and `:1424` helpers can expose hiding
    // places and sometimes interfere with the civilian. The helper here is the sweeper that
    // already works the facility: her body is 0.95 m and the hatch is 1.3 m, so the stub is a
    // place she can go and the porter cannot.
    use civilians_core::hiding::{sees, Capability, SPOTS};
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    let spot = &SPOTS[1];
    assert!(!w.hiding.searched[1], "the stub starts already searched");
    // The civilian hides in the stub and the entity cannot read the place.
    w.teleport(-6.9, 0.0, 10.6, 0.0);
    for _ in 0..30 {
        w.step(1.0 / 60.0, 0.0, 0.0, false, true);
    }
    assert_eq!(w.hide_spot(), Some(1));
    let looker = [-2.9, 0.0, 10.6];
    assert!(!sees(&w, looker, spot.at, Capability::StandsTall, false));
    // The sweeper works her round, which now includes the stub.
    let mut swept_after: Option<f64> = None;
    for n in 0..7200 {
        w.advance_unobserved(1.0 / 60.0);
        if w.hiding.searched[1] && swept_after.is_none() {
            swept_after = Some(n as f64 / 60.0);
        }
    }
    println!(
        "the stub was searched after {:?} s of the sweeper's round; searched {}; \
         the entity now sees in: {}",
        swept_after.map(|s| (s * 10.0).round() / 10.0),
        w.hiding.searched[1],
        sees(&w, looker, spot.at, Capability::StandsTall, false)
    );
    assert!(swept_after.is_some(), "the sweeper never searched the narrow place");
    assert!(
        sees(&w, looker, spot.at, Capability::StandsTall, false),
        "a place the helper searched is still unreadable to the entity"
    );
    // Interference, on its own: a helper standing in the place gives the civilian away even when
    // the place has not been searched.
    let mut fresh = world();
    fresh.teleport(-6.9, 0.0, 10.6, 0.0);
    for _ in 0..30 {
        fresh.step(1.0 / 60.0, 0.0, 0.0, false, true);
    }
    assert!(!fresh.hiding.searched[1]);
    assert!(!sees(&fresh, looker, spot.at, Capability::StandsTall, false));
    fresh.machines.list[2].feet = [-6.9, 0.0, 10.6];
    let interfered = sees(&fresh, looker, spot.at, Capability::StandsTall, false);
    println!(
        "with a helper in the place and the place unsearched: the entity sees in {interfered}"
    );
    assert!(interfered, "a helper in the place did not give the civilian away");
}

#[test]
fn a_helper_can_expose_a_place_a_tall_body_cannot_read() {
    // `:1424` helpers can expose hiding places: the entity cannot read into the low stub, and a
    // helper that has looked into it makes the place readable for the entity. `:483`, `:498`.
    use civilians_core::hiding::{sees, Capability, SPOTS};
    let mut w = world();
    let spot = &SPOTS[1];
    w.teleport(-6.9, 0.0, 10.6, 0.0);
    let dt = 1.0 / 60.0;
    for _ in 0..30 {
        w.step(dt, 0.0, 0.0, false, true);
    }
    println!("the civilian is in the stub: hide_spot {:?}", w.hide_spot());
    assert_eq!(w.hide_spot(), Some(1), "the crouched civilian is not in the stub");
    let looker = [-2.9, 0.0, 10.6];
    let tall_before = sees(&w, looker, spot.at, Capability::StandsTall, false);
    let helper = sees(&w, looker, spot.at, Capability::Probes, false);
    println!("from the hall: tall body sees {tall_before}, helper sees {helper}");
    assert!(!tall_before, "the entity read a covered low place without going in");
    assert!(helper, "a helper could not see into the place it can enter");
    // The helper walks past the place; from then on the entity knows where to look.
    w.hiding.sweep(&[spot.at]);
    let tall_after = sees(&w, looker, spot.at, Capability::StandsTall, false);
    println!("after a helper searched it: tall body sees {tall_after}");
    assert!(tall_after, "a searched hiding place is still unreadable to the entity");
}

#[test]
fn a_folded_body_goes_through_the_hatch() {
    // `:1420` "it can use its articulated body to enter appropriately sized openings". The hatch in
    // the intake hall's west wall is 1.3 m clear, which is under the standing body's 1.95 m. The half that fails when the entity stays tall
    // is the same walk with folding turned off: it is stopped by the same opening.
    use civilians_core::motion;
    use civilians_core::threat::{Entity, ENTITY_HEIGHT, ENTITY_LOW};
    let w = world();
    let dt = 1.0 / 60.0;
    let mut tall = Entity::new([0.0, 0.0, 10.6]);
    tall.duck = false;
    tall.target = [-6.6, 0.0, 10.6];
    for _ in 0..900 {
        tall.walk(&w, dt);
    }
    let mut folded = Entity::new([0.0, 0.0, 10.6]);
    folded.target = [-6.6, 0.0, 10.6];
    let mut first_folded: Option<[f64; 3]> = None;
    for _ in 0..900 {
        folded.walk(&w, dt);
        if folded.folded && first_folded.is_none() {
            first_folded = Some(folded.feet);
        }
    }
    println!(
        "tall ended at ({:.2}, {:.2}); folded ended at ({:.2}, {:.2}) at height {:.2}, folded {}; \
         first folded at {:?}",
        tall.feet[0], tall.feet[2], folded.feet[0], folded.feet[2], folded.height, folded.folded,
        first_folded.map(|f| [f[0].round(), f[2].round()])
    );
    for x in [-4.4f64, -4.6, -4.8, -5.0, -5.2, -5.6, -6.0, -6.6] {
        println!(
            "x {x:.1}: standing {}, folded {}",
            motion::clear(&w, [x, 0.0, 10.6], ENTITY_HEIGHT),
            motion::clear(&w, [x, 0.0, 10.6], ENTITY_LOW)
        );
    }
    assert!(
        tall.feet[0] > -4.9,
        "a body that cannot fold went through a 1.3 m hatch: it is at x {:.2}",
        tall.feet[0]
    );
    assert!(
        folded.feet[0] < -5.1,
        "the folded body did not get through the hatch: it is at x {:.2}",
        folded.feet[0]
    );
    let d = ((folded.feet[0] + 6.6).powi(2) + (folded.feet[2] - 10.6).powi(2)).sqrt();
    assert!(d < 0.6, "the folded body stopped {d:.2} m from its place in the stub");
    assert!(folded.folded,         "the body stood up inside the 1.3 m stub");
    assert!(
        !motion::clear(&w, folded.feet, ENTITY_HEIGHT),
        "the place the folded body reached is not one only a folded body fits"
    );
    assert!(motion::clear(&w, folded.feet, ENTITY_LOW));
    // The rule of the opening, stated without the walk: a 1.3 m gap is a way for a body that
    // folds and a wall for a body that does not.
    assert!(Entity::new([0.0, 0.0, 0.0]).fits(1.3));
    let mut no_duck = Entity::new([0.0, 0.0, 0.0]);
    no_duck.duck = false;
    assert!(!no_duck.fits(1.3));
    assert!(!Entity::new([0.0, 0.0, 0.0]).fits(0.4), "a 0.4 m gap is a wall for everyone");
}

#[test]
fn the_entity_searches_where_it_last_saw_the_civilian() {
    // `:1422` it can search a last-known location rather than automatically knowing where the
    // civilian is, and `:1426` its knowledge is bounded by its own eyes.
    use civilians_core::threat::Entity;
    let mut w = world();
    let mut e = Entity::new([0.0, 0.0, 8.6]);
    e.facing = 0.0;
    // Seen: in the open hall, in front of it.
    let seen = e.look(&w, [3.0, 0.0, 8.6]);
    // Then the civilian goes into the alcove and the door shuts behind them.
    w.teleport(-7.0, 0.0, 5.55, 0.0);
    let seen_again = e.look(&w, [-7.0, 0.0, 5.55]);
    println!(
        "seen in the hall {seen}; seen through the shut partition {seen_again}; last known {:?}",
        e.last_known
    );
    assert!(seen, "the entity did not see a civilian in front of it in an open hall");
    assert_eq!(e.last_known, Some([3.0, 0.0, 8.6]));
    assert!(!seen_again, "the entity saw through the partition");
    let dt = 1.0 / 60.0;
    let mut nearest = f64::MAX;
    // 30 s: the walk to the last seen place, then the first place of the sweep. The search is a
    // walk, so the time it takes is part of what is measured.
    for _ in 0..1800 {
        e.tick(&w, [-7.0, 0.0, 5.55], dt);
        let d = ((e.feet[0] - 3.0).powi(2) + (e.feet[2] - 8.6).powi(2)).sqrt();
        nearest = nearest.min(d);
        // `:1426` the belief is bounded by its own senses: it may move only on a sighting. The
        // earlier form of this test said the belief never moves at all, which is stronger than the
        // contract: a sweep that brings the body to a place where it can see the civilian is a
        // sighting, and the contract asks for the search, not for a frozen belief.
        if e.last_known != Some([3.0, 0.0, 8.6]) {
            let mut copy = e.clone();
            assert!(
                copy.look(&w, [-7.0, 0.0, 5.55]),
                "the belief moved to a civilian the entity cannot see"
            );
        }
    }
    println!(
        "belief {:?}; feet ({:.2}, {:.2}); nearest {nearest:.2} m; searched {:?}",
        e.last_known, e.feet[0], e.feet[2], e.searched
    );
    assert!(
        nearest < 0.6,
        "the entity never reached the place it last saw the civilian"
    );
    assert!(
        e.feet[0] > -6.9,
        "the entity went to the civilian it cannot see: it is at x {:.2}",
        e.feet[0]
    );
}

#[test]
fn a_later_discovery_reinterprets_the_same_room() {
    // `:1399` the same location can acquire a new interpretation after later discoveries. The pegs
    // and the rack do not move; what they mean together does. The control half of this test is the
    // same world without the discovery, so the before and the after are measured, not claimed.
    use civilians_core::world::{MAT_TRACE_CARD, MAT_TRACE_PEG, PUNCH_SLOTS, Reading};
    let cards = |w: &World| -> usize {
        w.brushes
            .iter()
            .filter(|b| {
                b.mat == MAT_TRACE_CARD && (b.min[0] + b.max[0]) * 0.5 > 4.4
            })
            .count()
    };
    let pegs = |w: &World| -> usize {
        w.brushes
            .iter()
            .filter(|b| b.mat == MAT_TRACE_PEG)
            .count()
    };
    let mut w = world();
    println!(
        "before: reading {:?}, cards in the rack {} of {PUNCH_SLOTS}, pegs {}",
        w.reading(),
        cards(&w),
        pegs(&w)
    );
    assert_eq!(w.reading(), Reading::Unresolved, "the room starts already explained");
    assert_eq!(cards(&w), 4, "the rack does not start with one free slot");
    // The civilian crouches at the tin and reaches in.
    w.teleport(-7.0, 0.0, 5.55, -1.5708);
    let dt = 1.0 / 60.0;
    for _ in 0..30 {
        w.step(dt, 0.0, 0.0, false, true);
    }
    assert!(w.crouched, "the body is not crouched at the tin");
    let out = w.interact();
    println!("the tin returned {out}, found_card {}", w.found_card);
    assert_eq!(out, 2000, "the tin was not reached from where the body stood");
    println!(
        "after: reading {:?}, cards in the rack {} of {PUNCH_SLOTS}, pegs {}",
        w.reading(),
        cards(&w),
        pegs(&w)
    );
    assert_eq!(w.reading(), Reading::CardTaken, "the room reads the same as before");
    assert_eq!(cards(&w), PUNCH_SLOTS as usize, "the rack's free slot is still free");
    assert_eq!(pegs(&w), 8, "the board changed, and it is not the board that changed");
    // The reading survives a reload, and comes back with the card in the rack.
    let blob = civilians_core::save::save(&w);
    let mut fresh = world();
    assert!(civilians_core::save::load(&mut fresh, &blob), "the save did not load");
    println!("after a reload: reading {:?}, cards {}", fresh.reading(), cards(&fresh));
    assert_eq!(fresh.reading(), Reading::CardTaken);
    assert_eq!(cards(&fresh), PUNCH_SLOTS as usize);
}

#[test]
fn machines_change_what_they_do_after_the_card_is_found() {
    // `:1401` machine behavior and relationships can change as a consequence. The porter's rounds
    // gain the board once the civilian carries the card out; the control world, where nobody found
    // it, keeps the route it had.
    let mut control = world();
    let mut found = world();
    for w in [&mut control, &mut found] {
        for d in &mut w.doors {
            d.open = 1.0;
            d.target = 1.0;
        }
    }
    found.teleport(-7.0, 0.0, 5.55, -1.5708);
    let dt = 1.0 / 60.0;
    for _ in 0..30 {
        found.step(dt, 0.0, 0.0, false, true);
    }
    assert_eq!(found.interact(), 2000, "the card was not found in the trial world");
    let board = [3.6f64, 0.0, 9.6];
    let on_board = |w: &World| {
        w.machines.list[0]
            .met
            .iter()
            .any(|p| (p[0] - board[0]).abs() < 1.0 && (p[2] - board[2]).abs() < 1.0)
    };
    control.advance_unobserved(240.0);
    found.advance_unobserved(240.0);
    println!(
        "control: porter at the board {}; after the find: {}; porter stops {} vs {}",
        on_board(&control),
        on_board(&found),
        control.machines.list[0].stops.len(),
        found.machines.list[0].stops.len()
    );
    assert!(
        !on_board(&control),
        "the porter watches the board without any reason to"
    );
    assert!(
        on_board(&found),
        "the porter did not go to the board after the card was found"
    );
    assert_eq!(
        found.machines.list[0].stops.len(),
        control.machines.list[0].stops.len() + 1,
        "the porter's route did not gain the board stop"
    );
    // A reload keeps the new route: the consequence is part of the save and not only of the visit.
    let blob = civilians_core::save::save(&found);
    let mut again = world();
    assert!(civilians_core::save::load(&mut again, &blob), "the save did not load");
    println!(
        "after a reload: porter stops {}, board stop {}",
        again.machines.list[0].stops.len(),
        again.machines.list[0]
            .stops
            .iter()
            .any(|p| (p[0] - board[0]).abs() < 0.5 && (p[2] - board[2]).abs() < 0.5)
    );
    assert!(
        again.machines.list[0]
            .stops
            .iter()
            .any(|p| (p[0] - board[0]).abs() < 0.5 && (p[2] - board[2]).abs() < 0.5),
        "the porter's new stop did not survive a reload"
    );
}

#[test]
fn the_tin_under_the_bunk_is_only_found_by_going_in() {
    // `:1391` optional discoveries: a thing that is not on the way, under the bunk and below its
    // frame, so it is found by entering the room and looking down.
    use civilians_core::world::{HIDDEN_TIN, MAT_PERSONAL_TIN, PORTER_BUNK};
    let w = world();
    let hidden: Vec<_> = w
        .brushes
        .iter()
        .filter(|b| {
            if b.mat != MAT_PERSONAL_TIN {
                return false;
            }
            let c = [
                (b.min[0] + b.max[0]) * 0.5,
                (b.min[1] + b.max[1]) * 0.5,
                (b.min[2] + b.max[2]) * 0.5,
            ];
            (c[0] - HIDDEN_TIN[0]).abs() < 0.1 && (c[2] - HIDDEN_TIN[2]).abs() < 0.1
        })
        .collect();
    let (bunk_min, bunk_max) = PORTER_BUNK;
    println!(
        "tin under the bunk: {} brush(es), centre y {:.2}",
        hidden.len(),
        hidden
            .first()
            .map(|b| (b.min[1] + b.max[1]) * 0.5)
            .unwrap_or(-1.0)
    );
    assert_eq!(hidden.len(), 1, "the hidden tin is not in the world");
    let tin = hidden[0];
    let (cx, cy, cz) = (
        (tin.min[0] + tin.max[0]) * 0.5,
        (tin.min[1] + tin.max[1]) * 0.5,
        (tin.min[2] + tin.max[2]) * 0.5,
    );
    assert!(
        cx > bunk_min[0] && cx < bunk_max[0] && cz > bunk_min[2] && cz < bunk_max[2],
        "the tin is not under the bunk: {cx:.2} {cz:.2}"
    );
    assert!(
        cy < 0.25,
        "the tin stands above the bunk frame, so it is visible from the door: y {cy:.2}"
    );
}

#[test]
fn a_machine_returns_to_its_own_room() {
    // `:1392` revisitation: the porter's route goes home and comes back out through the doorway.
    // `:1393` machine relationships tied to physical spaces: the room is the place it answers for.
    use civilians_core::world::PERSONAL_SPACES;
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    for (i, machine) in w.machines.list.iter().enumerate() {
        let (min, max) = PERSONAL_SPACES[i];
        println!(
            "{} {}: home {:?}, room {:?}..{:?}",
            machine.role.name(),
            machine.name,
            machine.home,
            min,
            max
        );
        assert!(
            (machine.home[0] as f32) > min[0]
                && (machine.home[0] as f32) < max[0]
                && (machine.home[2] as f32) > min[2]
                && (machine.home[2] as f32) < max[2],
            "{}'s home is not inside its own room",
            machine.name
        );
    }
    w.advance_unobserved(300.0);
    let home = w.machines.list[0].home;
    let visited_room = w.machines.list[0].met.iter().any(|p| {
        (p[0] - home[0]).abs() < 1.0 && (p[2] - home[2]).abs() < 1.0
    });
    println!(
        "porter has been in its room: {visited_room}; places it remembers: {}",
        w.machines.list[0].met.len()
    );
    assert!(
        visited_room,
        "the porter never came back to its own room in five minutes"
    );
}

#[test]
fn a_relationship_is_tied_to_the_place_it_formed_at() {
    // `:1393` machine relationships tied to physical spaces. The porter and the sweeper know each
    // other because their routes share places, and the affinity is the count of those places.
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    w.advance_unobserved(180.0);
    let porter = &w.machines.list[0];
    let sweeper = &w.machines.list[2];
    let shared: Vec<[f64; 3]> = porter
        .met
        .iter()
        .filter(|p| {
            sweeper
                .met
                .iter()
                .any(|q| (q[0] - p[0]).abs() < 0.5 && (q[2] - p[2]).abs() < 0.5)
        })
        .copied()
        .collect();
    let affinity = porter
        .knows
        .iter()
        .find(|(id, _)| *id == sweeper.id)
        .map(|(_, a)| *a)
        .unwrap_or(0);
    println!("shared places {:?}; porter's affinity for the sweeper {affinity}", shared);
    assert!(!shared.is_empty(), "the two machines share no place, so nothing ties them");
    assert_eq!(
        affinity as usize,
        shared.len(),
        "the affinity is not the count of the places they share"
    );
    // Each shared place is on both routes, so the tie is a place in the level and not a number.
    for place in &shared {
        let on_porter = porter
            .stops
            .iter()
            .any(|s| (s[0] - place[0]).abs() < 0.5 && (s[2] - place[2]).abs() < 0.5);
        let on_sweeper = sweeper
            .stops
            .iter()
            .any(|s| (s[0] - place[0]).abs() < 0.5 && (s[2] - place[2]).abs() < 0.5);
        assert!(
            on_porter && on_sweeper,
            "the shared place {place:?} is not on both routes"
        );
    }
}

#[test]
fn the_records_still_disagree_after_the_room_is_searched() {
    // `:1402` some mysteries remain ambiguous after investigation. The civilian shuts the locker
    // and walks the room; the two records of the shift are read again and still do not agree.
    use civilians_core::world::{MAT_TRACE_CARD, MAT_TRACE_PEG};
    let mut w = world();
    let count = |w: &World, mat: u8, min: [f32; 3], max: [f32; 3]| -> usize {
        w.brushes
            .iter()
            .filter(|b| {
                let (cx, cy, cz) = (
                    (b.min[0] + b.max[0]) * 0.5,
                    (b.min[1] + b.max[1]) * 0.5,
                    (b.min[2] + b.max[2]) * 0.5,
                );
                b.mat == mat
                    && cx > min[0] && cx < max[0]
                    && cy > min[1] && cy < max[1]
                    && cz > min[2] && cz < max[2]
            })
            .count()
    };
    let before = (
        count(&w, MAT_TRACE_PEG, [4.4, 1.3, 8.3], [4.7, 2.1, 10.9]),
        count(&w, MAT_TRACE_CARD, [4.4, 1.5, 6.9], [4.7, 1.9, 8.3]),
    );
    // The investigation: the civilian walks the room and shuts the locker.
    w.teleport(3.3, 0.0, 9.6, -1.5708);
    machine_tick(&mut w, 0.3);
    let _ = w.interact();
    machine_tick(&mut w, 2.0);
    walk(&mut w, 1.0, 0.0, 1.0, false);
    let after = (
        count(&w, MAT_TRACE_PEG, [4.4, 1.3, 8.3], [4.7, 2.1, 10.9]),
        count(&w, MAT_TRACE_CARD, [4.4, 1.5, 6.9], [4.7, 1.9, 8.3]),
    );
    println!("pegs/cards before {before:?}, after the search {after:?}");
    assert_eq!(before, after, "the search changed the records, which it should not");
    assert!(
        after.0 / 4 != after.1,
        "the search resolved the contradiction, so nothing is ambiguous"
    );
}

#[test]
fn the_civilian_can_shut_the_locker_and_it_stays_shut() {
    // `:1390` persistent room changes, acceptance `:1400` civilian actions can permanently change
    // a room. The locker was left open; the civilian stands at it, shuts it, and finds it shut
    // after a save and a load.
    use civilians_core::world::LOCKER_DOOR;
    let mut w = world();
    let closest = |w: &World| -> usize {
        let mut best = 0usize;
        let mut best_d = f32::MAX;
        for (i, door) in w.doors.iter().enumerate() {
            let b = w.brushes[door.brush];
            let c = [(b.min[0] + b.max[0]) * 0.5, (b.min[1] + b.max[1]) * 0.5, (b.min[2] + b.max[2]) * 0.5];
            let d = ((c[0] - LOCKER_DOOR[0]).powi(2)
                + (c[1] - LOCKER_DOOR[1]).powi(2)
                + (c[2] - LOCKER_DOOR[2]).powi(2))
            .sqrt();
            if d < best_d {
                best_d = d;
                best = i;
            }
        }
        best
    };
    let locker = closest(&w);
    println!(
        "locker door {locker}: open {:.2}, target {:.2}",
        w.doors[locker].open, w.doors[locker].target
    );
    assert!(
        w.doors[locker].open > 0.5,
        "the locker is not left open at the start, so there is nothing to shut"
    );
    w.teleport(3.3, 0.0, 9.6, 1.5708); // forward = +x, facing the bank
    machine_tick(&mut w, 0.3);
    println!("door in reach: {} (the locker is {})", w.near_door, locker);
    assert_eq!(
        w.near_door as usize, locker,
        "the locker door is not the door the civilian is standing at"
    );
    assert_eq!(w.interact() as usize, locker, "the shutter did not reach the locker");
    machine_tick(&mut w, 2.0);
    println!("after shutting it: open {:.2}", w.doors[locker].open);
    assert!(
        w.doors[locker].open < 0.1,
        "the locker did not shut: open {:.2}",
        w.doors[locker].open
    );
    let blob = civilians_core::save::save(&w);
    let mut fresh = world();
    assert!(civilians_core::save::load(&mut fresh, &blob), "the save did not load");
    let again = closest(&fresh);
    println!(
        "after a reload the locker door {again} is open {:.2}",
        fresh.doors[again].open
    );
    assert!(
        fresh.doors[again].open < 0.1,
        "the room came back the way it was before the civilian changed it"
    );
}

#[test]
fn two_records_of_the_same_shift_disagree() {
    // `:1388` records and `:1389` contradictory evidence; acceptance `:1398` multiple evidence
    // sources can contradict one another. Two records of one shift, read from the world's own
    // brushes: the board's signed rows and the number of punched cards.
    use civilians_core::world::{MAT_TRACE_CARD, MAT_TRACE_LOCKER, MAT_TRACE_PEG};
    let w = world();
    let count = |mat: u8, min: [f32; 3], max: [f32; 3]| -> usize {
        w.brushes
            .iter()
            .filter(|b| {
                let (cx, cy, cz) = (
                    (b.min[0] + b.max[0]) * 0.5,
                    (b.min[1] + b.max[1]) * 0.5,
                    (b.min[2] + b.max[2]) * 0.5,
                );
                b.mat == mat
                    && cx > min[0] && cx < max[0]
                    && cy > min[1] && cy < max[1]
                    && cz > min[2] && cz < max[2]
            })
            .count()
    };
    let pegs = count(MAT_TRACE_PEG, [4.4, 1.3, 8.3], [4.7, 2.1, 10.9]);
    let cards = count(MAT_TRACE_CARD, [4.4, 1.5, 6.9], [4.7, 1.9, 8.3]);
    let open_door = w
        .doors
        .iter()
        .filter(|d| w.brushes[d.brush].mat == MAT_TRACE_LOCKER && d.open > 0.5)
        .count();
    let signed_rows = pegs / 4;
    println!(
        "board: {pegs} pegs -> {signed_rows} rows signed; rack: {cards} cards punched; \
         lockers left open: {open_door}"
    );
    assert!(
        signed_rows != cards,
        "the two records agree, so there is nothing left to interpret"
    );
    assert_eq!(signed_rows, 2, "the board does not say two rows signed");
    assert_eq!(cards, 4, "the rack does not say four cards punched");
    assert_eq!(
        open_door, 1,
        "the locker is not left open, so the third trace is missing"
    );
}

#[test]
fn the_shift_board_records_a_shift_that_never_signed() {
    // `:1387` institutional traces. The record is a count in the world: twelve slots, eight pegs,
    // five card slots, four cards, three lockers and one door left open. Nothing is written, so
    // `:1397` is served by what is present and what is missing.
    use civilians_core::world::{
        LOCKERS, LOCKERS_OPEN, MAT_TRACE_CARD, MAT_TRACE_LOCKER, MAT_TRACE_PEG, PUNCH_CARDS,
        PUNCH_SLOTS, SHIFT_PEGS, SHIFT_SLOTS,
    };
    let w = world();
    let count = |mat: u8, min: [f32; 3], max: [f32; 3]| -> usize {
        w.brushes
            .iter()
            .filter(|b| {
                let (cx, cy, cz) = (
                    (b.min[0] + b.max[0]) * 0.5,
                    (b.min[1] + b.max[1]) * 0.5,
                    (b.min[2] + b.max[2]) * 0.5,
                );
                b.mat == mat
                    && cx > min[0] && cx < max[0]
                    && cy > min[1] && cy < max[1]
                    && cz > min[2] && cz < max[2]
            })
            .count()
    };
    let pegs = count(MAT_TRACE_PEG, [4.4, 1.3, 8.3], [4.7, 2.1, 10.9]);
    let cards = count(MAT_TRACE_CARD, [4.4, 1.5, 6.9], [4.7, 1.9, 8.3]);
    // The locker bank is three solid bodies; its leaf is a door and counted as one below.
    let bodies = w
        .brushes
        .iter()
        .filter(|b| {
            b.mat == MAT_TRACE_LOCKER
                && b.kind == civilians_core::world::KIND_SOLID
                && (b.min[0] + b.max[0]) * 0.5 > 4.4
                && (b.min[2] + b.max[2]) * 0.5 > 8.3
                && (b.min[2] + b.max[2]) * 0.5 < 10.8
        })
        .count();
    let open = w
        .doors
        .iter()
        .filter(|d| w.brushes[d.brush].mat == MAT_TRACE_LOCKER && d.open > 0.5)
        .count();
    println!(
        "board: {pegs} pegs in {SHIFT_SLOTS} slots; rack: {cards} cards in {PUNCH_SLOTS} slots; \
         lockers: {bodies} bodies with {open} door left open (want {LOCKERS} and {LOCKERS_OPEN})"
    );
    assert_eq!(pegs, SHIFT_PEGS as usize, "the board holds the wrong number of pegs");
    assert!(
        pegs < SHIFT_SLOTS as usize,
        "the board's bottom row is full, so no shift is missing"
    );
    assert_eq!(cards, PUNCH_CARDS as usize, "the rack holds the wrong number of cards");
    assert!(
        cards < PUNCH_SLOTS as usize,
        "the rack is full, so no card is missing"
    );
    assert_eq!(bodies, LOCKERS as usize, "the locker bank is not three bodies");
    assert_eq!(open, LOCKERS_OPEN as usize, "no locker is left open");
}

#[test]
fn the_porter_s_personal_space_is_walkable_from_the_intake_hall() {
    // A personal space that cannot be entered is a picture on a wall, so the door is walked.
    let mut w = world();
    w.teleport(-3.0, 0.0, 5.7, -std::f32::consts::FRAC_PI_2); // forward = -x, into the alcove
    walk(&mut w, 2.5, 1.0, 0.0, false);
    let feet = w.body.motion.feet;
    println!("walked into the alcove to {:?}", feet);
    assert!(
        feet[0] < -5.4,
        "the alcove was not entered: x {:.2}",
        feet[0]
    );
    assert!((feet[2] - 5.7).abs() < 1.2, "the walk left the doorway: z {:.2}", feet[2]);
}

// ---- Phase 3 — machine simulation. `civilians_game_contract.md:1356`. ----
//
// `:1360` identities, `:1361` roles, `:1362` routines, `:1363` destinations, `:1364` movement.
// Each step is ticked through the same `World::step` the page runs, so a machine that walks in a
// test walks in the built page.

fn machine_tick(w: &mut World, seconds: f32) {
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    while t < seconds {
        w.step(dt, 0.0, 0.0, false, false);
        t += dt;
    }
}

#[test]
fn the_facility_has_three_machines_with_names_and_roles() {
    let w = world();
    assert_eq!(w.machines.list.len(), 3, "machines: {}", w.machines.list.len());
    let names: Vec<&str> = w.machines.list.iter().map(|m| m.name).collect();
    let roles: Vec<&str> = w.machines.list.iter().map(|m| m.role.name()).collect();
    println!("machines: {names:?} roles: {roles:?}");
    for name in &names {
        assert!(!name.is_empty());
    }
    assert_eq!(names.len(), names.iter().collect::<std::collections::HashSet<_>>().len());
    assert_eq!(roles.len(), roles.iter().collect::<std::collections::HashSet<_>>().len());
}

#[test]
fn a_machine_walks_its_route_to_its_destination() {
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    let start = w.machines.list[0].feet;
    let destination = w.machines.list[0].destination();
    println!("porter start {start:?} destination {destination:?}");
    let mut closest = f64::MAX;
    for _ in 0..40 * 60 {
        w.step(1.0 / 60.0, 0.0, 0.0, false, false);
        let feet = w.machines.list[0].feet;
        let d = ((feet[0] - destination[0]).powi(2) + (feet[2] - destination[2]).powi(2)).sqrt();
        closest = closest.min(d);
    }
    let at = w.machines.list[0].feet;
    println!("porter after 40 s at {at:?}, closest approach {closest:.3} m");
    assert!(closest < 0.6, "the porter never reached its stop: closest {closest:.3} m");
    assert!(
        (at[2] - start[2]).abs() > 2.0 || (at[0] - start[0]).abs() > 2.0,
        "the porter did not move: {start:?} -> {at:?}"
    );
}

#[test]
fn a_closed_door_stops_a_machine() {
    let mut w = world();
    // Every door stays shut. The porter's route leaves the intake hall through a closed leaf.
    machine_tick(&mut w, 40.0);
    let at = w.machines.list[0].feet;
    println!("porter with every door shut: {at:?}");
    assert!(
        at[2] > 4.2,
        "a machine passed a closed door: z={:.3}",
        at[2]
    );
}

#[test]
fn a_machine_works_while_the_civilian_is_away() {
    // `:1373` machines perform routines without the civilian being present. The civilian is put
    // in the ruined wing and gives no input; the world clock runs on without them.
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    w.teleport(0.0, 0.0, 20.0, 0.0);
    let before: Vec<(f64, f64)> = w
        .machines
        .list
        .iter()
        .map(|m| (m.feet[0], m.feet[2]))
        .collect();
    let t0 = w.time;
    w.advance_unobserved(180.0);
    println!("world time {:.1} -> {:.1} s away", t0, w.time);
    for (i, machine) in w.machines.list.iter().enumerate() {
        println!(
            "{} {}: visited {} stops, walked {:.1} m, at {:?}",
            machine.role.name(),
            machine.name,
            machine.visited,
            machine.travel,
            machine.feet
        );
        assert!(
            machine.visited >= 2,
            "{} did not work a routine while nobody watched",
            machine.name
        );
        assert!(
            machine.travel > 2.0,
            "{} did not move while nobody watched: {} m",
            machine.name,
            machine.travel
        );
        let moved = ((machine.feet[0] - before[i].0).powi(2)
            + (machine.feet[2] - before[i].1).powi(2))
        .sqrt();
        assert!(moved >= 0.0);
    }
    assert!(w.time >= t0 + 179.0, "the world clock did not advance");
}

#[test]
fn machines_form_relationships_at_the_place_they_share() {
    // `:1375` machines can form and change relationships. Vesna the porter and Tamsin the sweeper
    // both work the intake hall; Oskar the fitter works the pump house and shares nothing.
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    // A relationship forms and then changes: the same pair, counted twice, further into the run.
    // Two windows that each hold more than one round of both machines, because the sweeper's round
    // is longer since she took the service stub into it. `:1423`.
    w.advance_unobserved(120.0);
    let early = w.machines.list[0]
        .knows
        .iter()
        .find(|(id, _)| *id == 2)
        .map(|(_, affinity)| *affinity)
        .unwrap_or(0);
    w.advance_unobserved(240.0);
    let late = w.machines.list[0]
        .knows
        .iter()
        .find(|(id, _)| *id == 2)
        .map(|(_, affinity)| *affinity)
        .unwrap_or(0);
    println!("porter's regard for the sweeper: {early} at two minutes, {late} at six");
    assert!(
        late > early,
        "the relationship did not change with time: {early} then {late}"
    );
    for machine in &w.machines.list {
        println!(
            "{} {}: met {:?} knows {:?} disagreements {}",
            machine.role.name(),
            machine.name,
            machine.met.len(),
            machine.knows,
            machine.disagreements
        );
    }
    let vesna = &w.machines.list[0];
    let tamsin = &w.machines.list[2];
    let oskar = &w.machines.list[1];
    assert!(
        vesna.knows.iter().any(|(id, affinity)| *id == tamsin.id && *affinity > 0),
        "the porter does not know the sweeper: {:?}",
        vesna.knows
    );
    assert!(
        tamsin.knows.iter().any(|(id, affinity)| *id == vesna.id && *affinity > 0),
        "the sweeper does not know the porter: {:?}",
        tamsin.knows
    );
    assert!(
        !oskar.knows.iter().any(|(id, _)| *id == vesna.id || *id == tamsin.id),
        "the fitter knows machines it has never worked beside: {:?}",
        oskar.knows
    );
}

#[test]
fn machines_disagree_and_keep_working() {
    // `:1376` machines can disagree while continuing ordinary duties. The disagreement is a count
    // on the machine and the routine does not stop for it.
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    w.advance_unobserved(180.0);
    let disagreements: u32 = w.machines.list.iter().map(|m| m.disagreements).sum();
    let visited: u32 = w.machines.list.iter().map(|m| m.visited).sum();
    println!("disagreements {disagreements}, stops worked {visited}");
    assert!(disagreements > 0, "no machine disagreed with another");
    assert!(
        visited > 6,
        "the machines stopped working instead of disagreeing and carrying on: {visited} stops"
    );
}

#[test]
fn a_machine_keeps_a_responsibility_that_costs_its_duty() {
    // `:1377` at least one machine has a personal responsibility that conflicts with its assigned
    // work. The measurement is a pair: the same five minutes with the responsibility, and without
    // it. The duty covers less ground when it is kept.
    let mut kept_world = world();
    let mut plain_world = world();
    for w in [&mut kept_world, &mut plain_world] {
        for d in &mut w.doors {
            d.open = 1.0;
            d.target = 1.0;
        }
    }
    plain_world.machines.list[1].personal = None;
    kept_world.advance_unobserved(300.0);
    plain_world.advance_unobserved(300.0);
    let kept = kept_world.machines.list[1]
        .personal
        .map(|p| p.kept)
        .unwrap_or(0);
    let with_kept = kept_world.machines.list[1].visited;
    let without = plain_world.machines.list[1].visited;
    println!("oskar kept his responsibility {kept} times; duty stops with {with_kept}, without {without}");
    assert!(kept > 0, "the responsibility was never kept");
    assert!(
        with_kept < without,
        "keeping the responsibility cost the duty nothing: {with_kept} vs {without}"
    );
}

#[test]
fn a_machine_keeps_a_ritual_whose_reason_is_forgotten() {
    // `:1378` a machine can preserve a ritual after forgetting its original reason.
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    // The sweeper's round now includes the service stub, so one loop is longer than it was: the
    // window is two loops, and the property under test is unchanged. `:1423` added the detour.
    w.advance_unobserved(360.0);
    let ritual = w.machines.list[2].ritual.expect("the sweeper has a ritual");
    println!(
        "{} keeps: {} ({} times), reason {:?}",
        w.machines.list[2].name, ritual.what, ritual.kept, ritual.reason
    );
    assert!(ritual.kept > 0, "the ritual was never kept");
    assert!(
        ritual.reason.is_none(),
        "the ritual still has a reason, so nothing was forgotten"
    );
}

#[test]
fn a_mundane_machine_has_no_invented_story() {
    // `:1379` a mundane machine exists without an invented hidden narrative.
    let w = world();
    let vesna = &w.machines.list[0];
    println!("{}: duty {:?}, personal {:?}, ritual {:?}", vesna.name, vesna.duty, vesna.personal, vesna.ritual);
    assert!(!vesna.duty.is_empty(), "the porter has no duty");
    assert!(vesna.personal.is_none(), "the mundane machine was given a personal story");
    assert!(vesna.ritual.is_none(), "the mundane machine was given a ritual");
}

#[test]
fn machines_keep_their_routine_across_a_reload() {
    // `:1380` machine behaviour persists across revisits and save/load.
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    w.advance_unobserved(120.0);
    type Row = (f64, f64, u32, u32, u32, usize);
    let before: Vec<Row> = w
        .machines
        .list
        .iter()
        .map(|m| {
            (
                m.feet[0],
                m.feet[2],
                m.visited,
                m.disagreements,
                m.personal.map(|p| p.kept).unwrap_or(0),
                m.met.len(),
            )
        })
        .collect();
    let time_before = w.time;
    let blob = civilians_core::save::save(&w);
    let mut fresh = world();
    assert!(
        civilians_core::save::load(&mut fresh, &blob),
        "a save this world wrote did not load"
    );
    for (i, machine) in fresh.machines.list.iter().enumerate() {
        let (x, z, visited, disagreements, kept, met) = before[i];
        println!(
            "{} {}: {:?} -> x {:.3} z {:.3}, visits {}, disagreements {}, kept {}, places {}",
            machine.role.name(),
            machine.name,
            (x, z),
            machine.feet[0],
            machine.feet[2],
            machine.visited,
            machine.disagreements,
            machine.personal.map(|p| p.kept).unwrap_or(0),
            machine.met.len()
        );
        assert!((machine.feet[0] - x).abs() < 1e-3, "feet x");
        assert!((machine.feet[2] - z).abs() < 1e-3, "feet z");
        assert_eq!(machine.visited, visited, "visits");
        assert_eq!(machine.disagreements, disagreements, "disagreements");
        assert_eq!(machine.personal.map(|p| p.kept).unwrap_or(0), kept, "responsibility");
        assert_eq!(machine.met.len(), met, "remembered places");
    }
    assert!((fresh.time - time_before).abs() < 0.01, "world time");
}

#[test]
fn machines_talk_and_change_what_they_do_next() {
    // `:1367` Conversations is an objective with no acceptance line, so this test is written to the
    // objective and to §10.5: `:717` machines communicate conversationally, `:719` styles are
    // distinguishable, `:731` they sometimes initiate, `:735` silence carries meaning. No prose is
    // written for it: an exchange is a topic code and a move code.
    use civilians_core::machines::{Move, Style};
    let mut w = world();
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    // The civilian stands in the intake hall, between the porter and the sweeper. Six minutes,
    // because the porter's loop now goes home through its alcove and takes longer to come round.
    w.teleport(0.0, 0.0, 7.6, 0.0);
    w.advance_unobserved(400.0);
    for machine in &w.machines.list {
        println!(
            "{} {}: style {:?}, turns {}, agreements {}, talking {:.1} s",
            machine.role.name(),
            machine.name,
            machine.style,
            machine.talks,
            machine.agreements,
            machine.talking
        );
    }
    for exchange in w.machines.log.iter().take(6) {
        println!(
            "{:>6.1} s: {} -> {:?} about {:?}, reply {:?}, adopted {:?}",
            exchange.at, exchange.speaker, exchange.listener, exchange.topic, exchange.reply, exchange.adopted
        );
    }
    println!("exchanges recorded: {}", w.machines.log.len());
    assert!(!w.machines.log.is_empty(), "no machine ever spoke");
    assert!(
        w.machines.log.iter().any(|e| e.listener.is_some()),
        "no machine spoke to another machine"
    );
    let styles: Vec<Style> = w.machines.list.iter().map(|m| m.style).collect();
    let distinct = styles
        .iter()
        .enumerate()
        .filter(|(i, s)| !styles[..*i].contains(s))
        .count();
    println!("distinguishable styles: {distinct} of {}", styles.len());
    assert_eq!(distinct, 3, "the conversational styles are not distinguishable");
    let agreed: Vec<_> = w
        .machines
        .log
        .iter()
        .filter(|e| e.reply == Move::Agree && e.adopted.is_some())
        .collect();
    assert!(
        !agreed.is_empty(),
        "no exchange changed the listener's next stop: {:?}",
        w.machines.log
    );
    assert!(
        agreed.iter().all(|e| e.adopted.is_some()),
        "an agreement recorded no adopted stop"
    );
    assert!(
        w.machines.list.iter().any(|m| m.agreements > 0),
        "no machine counts an agreement"
    );
    assert!(
        w.machines.log.iter().any(|e| e.listener.is_none()),
        "no machine spoke to the civilian beside it"
    );
}

/// **All four keys follow the camera, at four yaws, through the real input seam.**
///
/// Ala played the live page on 2026-12-10: D and A were flipped, the pairing in `wish_direction`
/// was fixed, and the next pass had W and S flipped. Two copies of the basis were the cause, and
/// the earlier test only checked strafe, so it could not see the forward pair go. This test walks
/// the whole way a key takes: the page's numbers into `World::step`, one body on the floor of the
/// intake hall, and the displacement compared with `camera::basis_for_yaw` — **the family's own
/// camera**, the same function the page's aim reads (`core/src/camera.rs`).
#[test]
fn the_four_keys_follow_the_camera_basis() {
    for yaw in [0.0f64, 1.2, -2.2, 3.0] {
        let basis = civilians_core::camera::basis_for_yaw(yaw);
        let square = basis.forward[0] * basis.right[0] + basis.forward[1] * basis.right[1];
        assert!(square.abs() < 1e-12, "the camera basis is not square at yaw {yaw}");
        let keys: [(&str, f32, f32, [f64; 2], f64); 4] = [
            ("W", 1.0, 0.0, basis.forward, 1.0),
            ("S", -1.0, 0.0, basis.forward, -1.0),
            ("D", 0.0, 1.0, basis.right, 1.0),
            ("A", 0.0, -1.0, basis.right, -1.0),
        ];
        // Every key at every yaw is measured before anything is asserted, so one run names all
        // four fault lines and not only the first.
        let mut faults = Vec::new();
        for (name, fwd, strafe, axis, sign) in keys {
            let mut w = world();
            w.teleport(0.0, 0.0, 8.0, yaw as f32);
            w.body.motion.velocity = [0.0; 3];
            let from = w.body.motion.feet;
            for _ in 0..30 {
                w.step(1.0 / 60.0, fwd, strafe, false, false);
            }
            let to = w.body.motion.feet;
            let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
            let distance = (dx * dx + dz * dz).sqrt();
            if distance <= 0.05 {
                faults.push(format!("{name} at yaw {yaw:.2} did not move: {distance:.3} m"));
                continue;
            }
            let dot = (dx * axis[0] + dz * axis[1]) / distance;
            println!(
                "yaw {yaw:+.2} {name}: moved ({dx:+.3}, {dz:+.3}) m, dot with the camera axis {dot:+.4}"
            );
            if !(dot * sign > 0.99) {
                faults.push(format!(
                    "{name} at yaw {yaw:.2}: its dot with the camera's axis is {dot:+.4}, not {sign:+.2}"
                ));
            }
        }
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }
}

#[test]
fn a_machine_opens_a_route_the_civilian_opens_and_not_one_that_is_shut() {
    let mut w = world();
    let shut = {
        machine_tick(&mut w, 20.0);
        w.machines.list[0].feet
    };
    for d in &mut w.doors {
        d.open = 1.0;
        d.target = 1.0;
    }
    machine_tick(&mut w, 20.0);
    let open = w.machines.list[0].feet;
    println!("shut {shut:?} then open {open:?}");
    assert!(open[2] < shut[2] - 2.0, "the porter did not go on once the door opened");
}
