//! End-to-end walk past the ladder hole on both gallery strips, with no teleport.
//!
//! The gallery hole is at x 18.6..19.8, z -12.3..-11.1 (`core/src/level.rs`). The north strip
//! between the north wall (z -13.7) and the hole (z -12.3) is 1.40 m clear; the east strip
//! between the hole (x 19.8) and the east wall (x 20.7) is 0.90 m clear. One body starts at the
//! authored spawn, opens every door on the way by facing it and pressing interact, climbs the
//! stairs, walks east along the north strip past the hole, then south along the east strip past
//! the hole to the gallery door. No segment teleports.

use civilians_core::level::test_facility;
use civilians_core::world::*;

const A_NORTH_DOOR: usize = 0;
const C_SOUTH_DOOR: usize = 1;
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
fn the_spawn_walks_past_the_ladder_hole_on_both_gallery_strips() {
    let mut w = world();
    // No teleport: the body starts at the authored spawn, standing on the intake hall floor.
    let start = feet(&w);
    assert!(
        (start[0]).abs() < 0.01 && (start[2] - 9.5).abs() < 0.01,
        "unexpected spawn feet: {start:?}"
    );
    wait(&mut w, 0.3);
    assert!(w.body.motion.grounded, "spawn body did not settle grounded");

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

    // North strip: walk east between the north wall (z -13.7) and the hole (z -12.3),
    // 1.40 m clear, until the body is east of the hole's east edge (x 19.8).
    walk_to(&mut w, 20.25, -13.0, 0.10, 4.0, "gallery north strip past the hole");
    let north = feet(&w);
    println!(
        "gallery north strip past the hole: feet ({:.2}, {:.2}, {:.2}) grounded={}",
        north[0], north[1], north[2], w.body.motion.grounded
    );
    assert!(north[1] > 3.8, "left the gallery floor on the north strip: feet {north:?}");
    assert!(north[0] > 19.8, "did not pass the hole's east edge on the north strip: x={:.2}", north[0]);

    // East strip: walk south between the hole (x 19.8) and the east wall (x 20.7),
    // 0.90 m clear, past the hole's south edge (z -11.1) onto the south slab.
    walk_to(&mut w, 20.25, -11.0, 0.10, 4.0, "gallery east strip past the hole");
    let east = feet(&w);
    println!(
        "gallery east strip past the hole: feet ({:.2}, {:.2}, {:.2}) grounded={}",
        east[0], east[1], east[2], w.body.motion.grounded
    );
    assert!(east[1] > 3.8, "left the gallery floor on the east strip: feet {east:?}");
    assert!(east[2] > -11.1, "did not pass the hole's south edge on the east strip: z={:.2}", east[2]);

    // Walk back north along the east strip to the gallery door lane (door centre z -12.75).
    walk_to(&mut w, 20.35, -12.75, 0.10, 3.0, "gallery east strip door lane");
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
