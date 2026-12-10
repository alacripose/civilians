//! C ABI for the CIVILIANS core. One door for the renderer and for probes.

pub mod level;
pub mod motion;
pub mod save;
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
pub extern "C" fn civ_lamp_count() -> u32 {
    state().lamps.len() as u32
}

/// The brush a lamp is drawn at.
#[no_mangle]
pub extern "C" fn civ_lamp_brush(i: u32) -> u32 {
    state().lamps.get(i as usize).map(|l| l.brush as u32).unwrap_or(u32::MAX)
}

/// Whether the lamp is lit. `civilians_game_contract.md:1335` asks that a lighting change can
/// be observed, so the renderer reads this every frame instead of assuming a lamp is on.
#[no_mangle]
pub extern "C" fn civ_lamp_on(i: u32) -> u32 {
    u32::from(state().lamps.get(i as usize).map(|l| l.on).unwrap_or(false))
}

#[no_mangle]
pub extern "C" fn civ_near_lamp() -> i32 {
    state().near_lamp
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
pub extern "C" fn civ_drawn_eye_x() -> f32 {
    state().drawn_eye()[0] as f32
}

#[no_mangle]
pub extern "C" fn civ_drawn_eye_z() -> f32 {
    state().drawn_eye()[2] as f32
}

/// The body velocity, in m/s: the walk measurement reads this to draw its curve.
#[no_mangle]
pub extern "C" fn civ_vel_x() -> f32 {
    state().body.motion.velocity[0] as f32
}

#[no_mangle]
pub extern "C" fn civ_vel_y() -> f32 {
    state().body.motion.velocity[1] as f32
}

#[no_mangle]
pub extern "C" fn civ_vel_z() -> f32 {
    state().body.motion.velocity[2] as f32
}

#[no_mangle]
pub extern "C" fn civ_sound_loss(ax: f32, ay: f32, az: f32, bx: f32, by: f32, bz: f32) -> f32 {
    state().sound_loss([ax, ay, az], [bx, by, bz])
}

/// The save and load foundation (`civilians_game_contract.md:1321`). The page writes the
/// bytes from `civ_save` into its own storage and hands them back to `civ_load`, so a
/// reloaded page continues from the pose it left. The buffer lives here so the renderer
/// reads it once instead of copying it twice.
static mut SAVE_BLOB: Option<Vec<u8>> = None;

static mut LOAD_BUF: Vec<u8> = Vec::new();

/// A buffer the page writes a save blob into, then hands to `civ_load`. The module owns the
/// memory, so the page never has to guess an offset in the heap: a reload needs a place to put
/// the bytes before the core can read them.
#[no_mangle]
pub extern "C" fn civ_load_buf(len: u32) -> *mut u8 {
    let mut buf = vec![0u8; len as usize];
    let ptr = buf.as_mut_ptr();
    unsafe {
        LOAD_BUF = buf;
    }
    ptr
}

#[no_mangle]
pub extern "C" fn civ_save() -> u32 {
    let blob = save::save(state());
    let len = blob.len() as u32;
    unsafe {
        SAVE_BLOB = Some(blob);
    }
    len
}

#[no_mangle]
pub extern "C" fn civ_save_ptr() -> *const u8 {
    unsafe {
        // Reached through the static's address, not through a shared reference to it: a
        // reference to a mutable static is what the compiler warns about, and the pointer
        // is all the caller wants.
        let slot = std::ptr::addr_of!(SAVE_BLOB);
        match (*slot).as_ref() {
            Some(blob) => blob.as_ptr(),
            None => std::ptr::null(),
        }
    }
}

/// Load a blob written by `civ_save`. Returns 0 for a blob the core does not know, and in
/// that case nothing in the world changes.
#[no_mangle]
pub extern "C" fn civ_load(ptr: *const u8, len: u32) -> u32 {
    if ptr.is_null() || len == 0 {
        return 0;
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len as usize) };
    u32::from(save::load(state(), bytes))
}

#[no_mangle]
pub extern "C" fn civ_solid_at(x: f32, y: f32, z: f32) -> u32 {
    if state().solid_at(x, y, z) {
        1
    } else {
        0
    }
}
