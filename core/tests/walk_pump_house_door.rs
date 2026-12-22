//! End-to-end walk from the spawn to the pump-house leaf, with no teleport.
//!
//! Every segment is walked by the real movement step and every door is opened by facing it and
//! pressing the interact key. On `main` the pump-house leaf is door index 2, in the machine hall's
//! west wall (`core/src/level.rs`, `district_door(Side::W, -9.0, 1.6, 0.0, 2.4, MAT_DOOR_PUMP)`).
//! The walk stops at the door, as the ticket asks; walking into the pump house is a separate
//! ticket.

use civilians_core::level::test_facility;
use civilians_core::world::*;

const A_NORTH_DOOR: usize = 0;
const C_SOUTH_DOOR: usize = 1;
const PUMP_DOOR: usize = 2;

const DT: f64 = 1.0 / 60.0;

fn world() -> World {
    let mut w = test_facility();
    w.brush_pack();
    // The entity is parked far away: this test is the civilian's walk and the doors, not a chase.
    w.entity.feet = [60.0, 0.0, 60.0];
    w.entity.last_known = None;
    w
}

fn feet(w: &World) -> [f64; 3] {
    w.body.motion.feet
}

fn wait(w: &mut World, seconds: f32) {
    let mut t = 0.0;
    while t < seconds {
        w.step(DT as f32, 0.0, 0.0, false, false);
        t += DT as f32;
    }
}

fn door_center(w: &World, index: usize) -> [f64; 3] {
    let b = w.brushes[w.doors[index].brush];
    [
        ((b.min[0] + b.max[0]) * 0.5) as f64,
        ((b.min[1] + b.max[1]) * 0.5) as f64,
        ((b.min[2] + b.max[2]) * 0.5) as f64,
    ]
}

fn face(w: &mut World, x: f64, z: f64) {
    let p = feet(w);
    w.set_yaw((x - p[0]).atan2(z - p[2]) as f32);
}

fn face_door(w: &mut World, index: usize) {
    let c = door_center(w, index);
    face(w, c[0], c[2]);
}

fn walk_to(w: &mut World, x: f64, z: f64, tolerance: f64, max_seconds: f32, label: &str) {
    let mut t = 0.0;
    while t < max_seconds {
        let p = feet(w);
        let dx = x - p[0];
        let dz = z - p[2];
        if (dx * dx + dz * dz).sqrt() < tolerance {
            return;
        }
        w.set_yaw(dx.atan2(dz) as f32);
        w.step(DT as f32, 1.0, 0.0, false, false);
        t += DT as f32;
    }
    let p = feet(w);
    panic!(
        "could not walk to {label} ({x:.2}, {z:.2}); stopped at ({:.2}, {:.2}, {:.2})",
        p[0], p[1], p[2]
    );
}

fn open_door(w: &mut World, index: usize, label: &str) {
    face_door(w, index);
    // One idle step refreshes near_door against the new facing.
    w.step(DT as f32, 0.0, 0.0, false, false);
    assert_eq!(
        w.near_door as usize, index,
        "{label}: faced door but near_door is {} (expected {index})",
        w.near_door
    );
    let got = w.interact();
    assert_eq!(got as usize, index, "{label}: interact returned {got}, expected {index}");
    wait(w, 2.0);
    assert!(
        w.doors[index].target > 0.5,
        "{label}: door did not start opening (target {})",
        w.doors[index].target
    );
    assert!(
        w.doors[index].open > 0.9,
        "{label}: door did not open (open {})",
        w.doors[index].open
    );
}

#[test]
fn the_spawn_walks_to_the_pump_house_leaf_and_opens_it() {
    let mut w = world();
    // No teleport: the body starts at the authored spawn, standing on the intake hall floor.
    let start = feet(&w);
    assert!(
        (start[0]).abs() < 0.01 && (start[2] - 9.5).abs() < 0.01,
        "unexpected spawn feet: {start:?}"
    );
    wait(&mut w, 0.3);
    assert!(w.body.motion.grounded, "spawn body did not settle grounded");

    // On main, door index 2 is the pump-house leaf in the machine hall's west wall.
    let pump = door_center(&w, PUMP_DOOR);
    assert!(
        pump[0] > -7.2 && pump[0] < -6.5 && (pump[2] + 9.0).abs() < 0.01 && pump[1] > 1.0 && pump[1] < 1.4,
        "door index 2 is not the pump-house leaf: center {pump:?}"
    );

    // Intake hall to the corridor through the north door.
    walk_to(&mut w, 0.0, 5.4, 0.25, 8.0, "intake north door lane");
    open_door(&mut w, A_NORTH_DOOR, "intake north door");
    walk_to(&mut w, 0.0, 0.0, 0.3, 8.0, "corridor");

    // Corridor through the machine hall south door.
    walk_to(&mut w, 0.0, -2.8, 0.25, 6.0, "machine hall door lane");
    open_door(&mut w, C_SOUTH_DOOR, "machine hall south door");
    walk_to(&mut w, 0.0, -6.0, 0.3, 6.0, "machine hall");

    // Across the machine hall to the pump-house lane on the west wall.
    walk_to(&mut w, -3.0, -8.5, 0.3, 8.0, "machine hall west");
    walk_to(&mut w, -5.4, -9.0, 0.15, 6.0, "pump-house door lane");

    // Face the pump-house leaf, press interact, and watch it open.
    face_door(&mut w, PUMP_DOOR);
    w.step(DT as f32, 0.0, 0.0, false, false);
    assert_eq!(
        w.near_door as usize, PUMP_DOOR,
        "faced the pump-house leaf but near_door is {} (expected {PUMP_DOOR})",
        w.near_door
    );
    let got = w.interact();
    assert_eq!(
        got as usize, PUMP_DOOR,
        "pump-house leaf: interact returned {got}, expected {PUMP_DOOR}"
    );
    wait(&mut w, 2.0);
    assert!(
        w.doors[PUMP_DOOR].target > 0.5,
        "pump-house leaf did not start opening (target {})",
        w.doors[PUMP_DOOR].target
    );
    assert!(
        w.doors[PUMP_DOOR].open > 0.9,
        "pump-house leaf did not open (open {})",
        w.doors[PUMP_DOOR].open
    );

    let p = feet(&w);
    println!(
        "pump-house door: index {} open={:.2} target={:.2} feet ({:.2}, {:.2}, {:.2})",
        got, w.doors[PUMP_DOOR].open, w.doors[PUMP_DOOR].target, p[0], p[1], p[2]
    );
}
