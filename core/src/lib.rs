//! C ABI for the CIVILIANS core. One door for the renderer and for probes.

pub mod level;
pub mod motion;
pub mod world;

pub use world::*;

static mut STATE: *mut World = std::ptr::null_mut();

fn state() -> &'static mut World {
    unsafe {
        if STATE.is_null() {
            STATE = Box::into_raw(Box::new(World::default()));
        }
        &mut *STATE
    }
}

pub const FLAG_GROUNDED: u32 = 1;
pub const FLAG_CLIMBING: u32 = 2;
pub const FLAG_CROUCHED: u32 = 4;
pub const FLAG_NEAR_DOOR: u32 = 8;

#[no_mangle]
pub extern "C" fn civ_init() -> u32 {
    let w = state();
    *w = level::test_facility();
    w.brush_pack();
    w.brushes.len() as u32
}

#[no_mangle]
pub extern "C" fn civ_brush_count() -> u32 {
    state().brushes.len() as u32
}

#[no_mangle]
pub extern "C" fn civ_brush_ptr() -> *const f32 {
    state().pack.as_ptr()
}

#[no_mangle]
pub extern "C" fn civ_brush_pack_len() -> u32 {
    state().pack.len() as u32
}

#[no_mangle]
pub extern "C" fn civ_door_count() -> u32 {
    state().doors.len() as u32
}

#[no_mangle]
pub extern "C" fn civ_door_brush(i: u32) -> u32 {
    state().doors.get(i as usize).map(|d| d.brush as u32).unwrap_or(u32::MAX)
}

#[no_mangle]
pub extern "C" fn civ_door_open_at(brush: u32) -> f32 {
    let w = state();
    w.doors
        .iter()
        .find(|d| d.brush == brush as usize)
        .map(|d| d.open)
        .unwrap_or(0.0)
}

#[no_mangle]
pub extern "C" fn civ_tick(dt_ms: f32, fwd: f32, strafe: f32, jump: u32, crouch: u32) -> u32 {
    let w = state();
    w.step(dt_ms / 1000.0, fwd, strafe, jump != 0, crouch != 0);
    let mut flags = 0;
    if w.body.motion.grounded {
        flags |= FLAG_GROUNDED;
    }
    if w.climbing {
        flags |= FLAG_CLIMBING;
    }
    if w.crouched {
        flags |= FLAG_CROUCHED;
    }
    if w.near_door >= 0 {
        flags |= FLAG_NEAR_DOOR;
    }
    flags
}

#[no_mangle]
pub extern "C" fn civ_interact() -> i32 {
    state().interact()
}

#[no_mangle]
pub extern "C" fn civ_near_door() -> i32 {
    state().near_door
}

#[no_mangle]
pub extern "C" fn civ_look(dx: f32, dy: f32) {
    state().look(dx, dy);
}

#[no_mangle]
pub extern "C" fn civ_teleport(x: f32, y: f32, z: f32, yaw: f32) {
    state().teleport(x, y, z, yaw);
}

#[no_mangle]
pub extern "C" fn civ_player_x() -> f32 {
    state().body.motion.feet[0] as f32
}

#[no_mangle]
pub extern "C" fn civ_player_y() -> f32 {
    state().body.motion.feet[1] as f32
}

#[no_mangle]
pub extern "C" fn civ_player_z() -> f32 {
    state().body.motion.feet[2] as f32
}

#[no_mangle]
pub extern "C" fn civ_player_yaw() -> f32 {
    state().yaw
}

#[no_mangle]
pub extern "C" fn civ_player_pitch() -> f32 {
    state().pitch
}

/// The eye at the last step: the physics number, in the pose that step ran with.
#[no_mangle]
pub extern "C" fn civ_eye_y() -> f32 {
    state().eye()[1] as f32
}

/// The eye the frame is drawn at: between the two most recent steps, so 20 Hz
/// physics does not look like 20 Hz stutter.
#[no_mangle]
pub extern "C" fn civ_drawn_eye_y() -> f32 {
    state().drawn_eye()[1] as f32
}

#[no_mangle]
pub extern "C" fn civ_sound_loss(ax: f32, ay: f32, az: f32, bx: f32, by: f32, bz: f32) -> f32 {
    state().sound_loss([ax, ay, az], [bx, by, bz])
}

#[no_mangle]
pub extern "C" fn civ_solid_at(x: f32, y: f32, z: f32) -> u32 {
    if state().solid_at(x, y, z) {
        1
    } else {
        0
    }
}
