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
