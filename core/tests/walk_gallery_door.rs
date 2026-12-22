//! End-to-end walk from the spawn to the gallery door, with no teleport.
//!
//! Every segment is walked by the real movement step and every door is opened by facing it and
//! pressing the interact key. On `main` the gallery door is door index 5: two doors added after the
//! blockout (the pump-house door at index 2 and the machine-hall link at index 3) sit before it.

use civilians_core::level::test_facility;
use civilians_core::world::*;

const A_NORTH_DOOR: usize = 0;
const C_SOUTH_DOOR: usize = 1;
const PUMP_DOOR: usize = 2;
const LINK_WEST_DOOR: usize = 3;
const LINK_EAST_DOOR: usize = 4;
const GALLERY_DOOR: usize = 5;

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
fn the_spawn_walks_to_the_gallery_door_and_opens_it() {
    let mut w = world();
    // No teleport: the body starts at the authored spawn, standing on the intake hall floor.
    let start = feet(&w);
    assert!(
        (start[0]).abs() < 0.01 && (start[2] - 9.5).abs() < 0.01,
        "unexpected spawn feet: {start:?}"
    );
    wait(&mut w, 0.3);
    assert!(w.body.motion.grounded, "spawn body did not settle grounded");

    // On main, door index 2 is the pump-house leaf, not the gallery door.
    let pump = door_center(&w, PUMP_DOOR);
    assert!(
        pump[0] < -6.0 && pump[2] < -8.0 && pump[1] < 1.5,
        "door index 2 is not the pump-house door: center {pump:?}"
    );
    let gallery = door_center(&w, GALLERY_DOOR);
    assert!(
        gallery[0] > 20.0 && gallery[0] < 21.0 && gallery[1] > 4.8 && gallery[1] < 5.2,
        "door index 5 is not the gallery door: center {gallery:?}"
    );

    // Intake hall to the corridor through the north door.
    walk_to(&mut w, 0.0, 5.4, 0.25, 8.0, "intake north door lane");
    open_door(&mut w, A_NORTH_DOOR, "intake north door");
    walk_to(&mut w, 0.0, 0.0, 0.3, 8.0, "corridor");

    // Corridor through the machine hall south door.
    walk_to(&mut w, 0.0, -2.8, 0.25, 6.0, "machine hall door lane");
    open_door(&mut w, C_SOUTH_DOOR, "machine hall south door");
    walk_to(&mut w, 0.0, -6.0, 0.3, 6.0, "machine hall");

    // Machine hall through the standing link beside the crawl duct.
    walk_to(&mut w, 5.4, -12.0, 0.25, 12.0, "link west door lane");
    open_door(&mut w, LINK_WEST_DOOR, "link west door");
    walk_to(&mut w, 12.3, -12.0, 0.25, 8.0, "link corridor");
    open_door(&mut w, LINK_EAST_DOOR, "link east door");
    walk_to(&mut w, 14.2, -13.0, 0.3, 6.0, "stairwell");

    // Climb the stairs, walking forward one step per frame until the gallery edge.
    face(&mut w, 19.45, -13.0);
    let mut climbed = 0.0f32;
    while feet(&w)[0] < 19.42 && climbed < 10.0 {
        w.step(DT as f32, 1.0, 0.0, false, false);
        climbed += DT as f32;
    }
    let top = feet(&w);
    println!(
        "gallery stairs: feet ({:.2}, {:.2}, {:.2}) in {:.1} s grounded={}",
        top[0], top[1], top[2], climbed, w.body.motion.grounded
    );
    assert!(top[1] > 3.8, "did not climb the stairs to the gallery: y={:.2}", top[1]);
    assert!(top[0] >= 19.38, "did not reach the gallery edge: x={:.2}", top[0]);

    // The north strip between the wall (z -14..-13.7) and the ladder hole (z -13.4..-12.2)
    // is 0.3 m wide, narrower than the 0.56 m body. Walk south along the west strip beside the
    // hole onto the broad south slab, then east to the gallery door on the east wall.
    walk_to(&mut w, 19.46, -13.0, 0.10, 3.0, "gallery west strip north");
    walk_to(&mut w, 19.46, -12.0, 0.15, 3.0, "gallery west strip south");
    // The closed door leaf (z -13.45..-12.05) and the east wall stop the body centre at x 20.42,
    // so the lane is the south slab just clear of the leaf, facing north-west at the door.
    walk_to(&mut w, 20.4, -11.72, 0.10, 4.0, "gallery south slab door lane");
    assert!(
        feet(&w)[1] > 3.8,
        "left the gallery floor on the way to the door: feet {:?}",
        feet(&w)
    );

    // Face the gallery door, press interact, and watch it open.
    open_door(&mut w, GALLERY_DOOR, "gallery door");
    let p = feet(&w);
    println!(
        "gallery door: index {GALLERY_DOOR} open={:.2} target={:.2} feet ({:.2}, {:.2}, {:.2})",
        w.doors[GALLERY_DOOR].open, w.doors[GALLERY_DOOR].target, p[0], p[1], p[2]
    );
}
