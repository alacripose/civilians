//! Phase 0 probes. Each test states a behaviour the prototype claims and
//! measures it on the authored facility. A failing test means the claim is
//! false, not that the test is strict.
//!
//! The body is `motion::Player` — the family's controller — so a probe reads
//! `w.body.motion.feet` for the position and `w.body.motion.grounded` for the
//! contact. The pose and the look stay on the world, because they are the
//! world's, not the movement's.

use civilians_core::level::test_facility;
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
    w.teleport(-5.0, 0.0, -8.0, std::f32::consts::FRAC_PI_2); // forward = -x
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
    w.teleport(0.0, 0.0, -5.5, std::f32::consts::PI); // forward = +z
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
    w.teleport(13.9, 0.0, -13.0, -std::f32::consts::FRAC_PI_2); // forward = +x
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
    w.teleport(20.1, 0.0, -12.8, 0.0); // forward = -z, inside the ladder volume
    settle(&mut w);
    walk(&mut w, 4.0, 1.0, 0.0, false);
    println!("ladder: y={:.2} climbing={}", feet(&w)[1], w.climbing);
    assert!(feet(&w)[1] > 3.8, "did not climb: y={}", feet(&w)[1]);
    // At the top, forward walks onto the gallery slab north of the hole.
    walk(&mut w, 1.2, 1.0, 0.0, false);
    let p = feet(&w);
    println!("off ladder: x={:.2} y={:.2} z={:.2}", p[0], p[1], p[2]);
    assert!(p[2] < -13.4, "did not step onto the gallery");
    assert!((p[1] - 3.9).abs() < 0.08, "y={}", p[1]);
}

#[test]
fn the_duct_needs_a_crouch() {
    let mut w = world();
    w.teleport(5.5, 0.0, -9.175, -std::f32::consts::FRAC_PI_2); // forward = +x
    settle(&mut w);
    walk(&mut w, 4.0, 1.0, 0.0, false);
    let standing_x = feet(&w)[0];
    println!("standing at duct: x={standing_x:.3}");
    assert!(standing_x < 6.7, "a standing civilian entered the duct");

    w.teleport(5.5, 0.0, -9.175, -std::f32::consts::FRAC_PI_2);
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
    for z in [-13.0f64, -13.33, -13.4, -13.6, -13.8, -14.2] {
        for x in [20.1f64, 19.7] {
            let floor = w.floor_under(x, z, 4.5);
            let ceil = w.ceiling_over(x, z, 0.0);
            println!("  x={x:.2} z={z:.2} floor_under={floor:?} ceiling_over={ceil:?}");
        }
    }
    let mut w2 = world();
    w2.teleport(20.1, 0.0, -12.8, 0.0);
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

// ---- Phase 3 — machine simulation. `civilians_game_contract.md:1356`. ----
//
// `:1357` identities, `:1358` roles, `:1359` routines, `:1360` destinations, `:1361` movement.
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
