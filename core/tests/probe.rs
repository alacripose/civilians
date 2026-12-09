//! Phase 0 probes. Each test states a behaviour the prototype claims and
//! measures it on the authored facility. A failing test means the claim is
//! false, not that the test is strict.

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

#[test]
fn the_facility_builds_with_doors() {
    let w = world();
    assert!(w.brushes.len() > 60, "brushes: {}", w.brushes.len());
    assert_eq!(w.doors.len(), 3, "doors: {}", w.doors.len());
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
    assert!((w.player.pos[1] - 0.0).abs() < 0.01, "y: {}", w.player.pos[1]);
    assert!(w.player.grounded);
}

#[test]
fn a_closed_door_stops_the_civilian_and_an_open_one_does_not() {
    let mut w = world();
    walk(&mut w, 4.0, 1.0, 0.0, false);
    let stopped = w.player.pos[2];
    println!("closed door: stopped at z={stopped:.3}");
    assert!(stopped > 4.3, "walked through a closed door to z={stopped:.3}");

    let opened = w.interact();
    println!("interact returned door index {opened}, near={}", w.near_door);
    assert_eq!(opened, 0);
    walk(&mut w, 4.0, 0.0, 0.0, false); // door slides open
    assert!(w.doors[0].open > 0.9, "door open: {}", w.doors[0].open);
    walk(&mut w, 3.0, 1.0, 0.0, false);
    println!("after opening: z={:.3}", w.player.pos[2]);
    assert!(w.player.pos[2] < 0.0, "did not reach the corridor");
}

#[test]
fn a_wall_refuses_the_civilian() {
    let mut w = world();
    w.teleport(-5.0, 0.0, -8.0, std::f32::consts::FRAC_PI_2); // forward = -x
    settle(&mut w);
    walk(&mut w, 3.0, 1.0, 0.0, false);
    println!("west wall: x={:.3}", w.player.pos[0]);
    assert!(w.player.pos[0] > -6.5, "passed the west wall at x={}", w.player.pos[0]);
    assert!(w.player.pos[0] < -6.0, "did not reach the wall");
}

#[test]
fn a_closed_barrier_in_the_hall_refuses_the_civilian() {
    let mut w = world();
    w.teleport(0.0, 0.0, -5.5, std::f32::consts::PI); // forward = +z
    settle(&mut w);
    walk(&mut w, 3.0, 1.0, 0.0, false);
    println!("hall door: z={:.3}", w.player.pos[2]);
    assert!(w.player.pos[2] < -4.25, "passed the closed hall door");
    let index = w.interact();
    println!("hall door index {index}, target {}", w.doors[index as usize].target);
    assert!(index >= 0, "no door in reach at the closed barrier");
    assert!(w.doors[index as usize].target > 0.5);
    walk(&mut w, 3.0, 1.0, 0.0, false);
    println!("after opening: z={:.3}", w.player.pos[2]);
    assert!(w.player.pos[2] > -3.9, "did not pass the open door");
}

#[test]
fn the_stairs_rise_to_the_gallery() {
    let mut w = world();
    w.teleport(13.9, 0.0, -13.0, -std::f32::consts::FRAC_PI_2); // forward = +x
    settle(&mut w);
    walk(&mut w, 9.0, 1.0, 0.0, false);
    println!(
        "stairs: x={:.2} y={:.2} z={:.2} grounded={}",
        w.player.pos[0], w.player.pos[1], w.player.pos[2], w.player.grounded
    );
    assert!(w.player.pos[1] > 3.8, "did not climb: y={}", w.player.pos[1]);
    assert!(w.player.pos[0] > 19.4, "did not reach the gallery: x={}", w.player.pos[0]);
}

#[test]
fn the_ladder_climbs_to_the_gallery() {
    let mut w = world();
    w.teleport(20.1, 0.0, -12.8, 0.0); // forward = -z, inside the ladder volume
    settle(&mut w);
    walk(&mut w, 4.0, 1.0, 0.0, false);
    println!("ladder: y={:.2} climbing={}", w.player.pos[1], w.player.climbing);
    assert!(w.player.pos[1] > 3.8, "did not climb: y={}", w.player.pos[1]);
    // At the top, forward walks onto the gallery slab north of the hole.
    walk(&mut w, 1.2, 1.0, 0.0, false);
    println!("off ladder: x={:.2} y={:.2} z={:.2}", w.player.pos[0], w.player.pos[1], w.player.pos[2]);
    assert!(w.player.pos[2] < -13.4, "did not step onto the gallery");
    assert!((w.player.pos[1] - 3.9).abs() < 0.08, "y={}", w.player.pos[1]);
}

#[test]
fn the_duct_needs_a_crouch() {
    let mut w = world();
    w.teleport(5.5, 0.0, -9.175, -std::f32::consts::FRAC_PI_2); // forward = +x
    settle(&mut w);
    walk(&mut w, 4.0, 1.0, 0.0, false);
    let standing_x = w.player.pos[0];
    println!("standing at duct: x={standing_x:.3}");
    assert!(standing_x < 6.7, "a standing civilian entered the duct");

    w.teleport(5.5, 0.0, -9.175, -std::f32::consts::FRAC_PI_2);
    walk(&mut w, 14.0, 1.0, 0.0, true);
    println!("crouched: x={:.3} z={:.3} crouched={}", w.player.pos[0], w.player.pos[2], w.player.crouched);
    assert!(w.player.pos[0] > 8.0, "a crouched civilian did not enter the duct");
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

