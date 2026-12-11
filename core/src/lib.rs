//! C ABI for the CIVILIANS core. One door for the renderer and for probes.

pub mod camera;
pub mod hiding;
pub mod level;
pub mod machines;
pub mod motion;
pub mod save;
pub mod story;
pub mod threat;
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

/// How many discoveries the civilian has made, and whether the central story stands. The page
/// keeps no story state of its own, and the ending is a core value: this is the instrument a play
/// session reports with, not a word of the ending itself. `:1399`, `:1568`.
#[no_mangle]
pub extern "C" fn civ_found() -> u32 {
    state().story.order.len() as u32
}

#[no_mangle]
pub extern "C" fn civ_central() -> u32 {
    if state().story.central() {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn civ_interact() -> i32 {
    state().interact()
}

/// The entity that comes looking, drawn from the core like a machine: the page keeps no position
/// of its own. `:1404`.
#[no_mangle]
pub extern "C" fn civ_entity_x() -> f32 {
    state().entity.feet[0] as f32
}

#[no_mangle]
pub extern "C" fn civ_entity_y() -> f32 {
    state().entity.feet[1] as f32
}

#[no_mangle]
pub extern "C" fn civ_entity_z() -> f32 {
    state().entity.feet[2] as f32
}

#[no_mangle]
pub extern "C" fn civ_entity_facing() -> f32 {
    state().entity.facing as f32
}

#[no_mangle]
pub extern "C" fn civ_entity_height() -> f32 {
    state().entity.height as f32
}

#[no_mangle]
pub extern "C" fn civ_entity_knows() -> u32 {
    u32::from(state().entity.last_known.is_some())
}

/// Whether the entity sees the civilian this tick. `:1471` threat balance: a body in the dark or
/// behind cover is a body it cannot see, and the page can draw that difference.
#[no_mangle]
pub extern "C" fn civ_entity_seen() -> u32 {
    u32::from(state().entity.seeing)
}

/// The civilian is caught: the entity is at arm's length of a body it saw a moment ago. `:1471`.
/// It is a state and not an ending; the contract leaves the consequence of a capture open.
#[no_mangle]
pub extern "C" fn civ_caught() -> u32 {
    u32::from(state().caught)
}

/// The pose that lets a body into a low place, and the place it is in, or -1. `:483`, `:490`.
#[no_mangle]
pub extern "C" fn civ_crouched() -> u32 {
    u32::from(state().crouched)
}

#[no_mangle]
pub extern "C" fn civ_hide_spot() -> i32 {
    state().hide_spot().map(|i| i as i32).unwrap_or(-1)
}

/// The threat's numbers, so a run reports the intended values from the core instead of copying
/// them into a tool. `:1471`.
#[no_mangle]
pub extern "C" fn civ_threat_sight() -> f32 {
    crate::threat::SIGHT as f32
}

#[no_mangle]
pub extern "C" fn civ_threat_catch() -> f32 {
    crate::threat::CATCH as f32
}

#[no_mangle]
pub extern "C" fn civ_threat_speed() -> f32 {
    crate::threat::ENTITY_SPEED as f32
}

/// Where the entity is walking to. A still harness sets it so a still can show a route the
/// facility's own errand does not take; the walk itself is still the core's.
#[no_mangle]
pub extern "C" fn civ_entity_go(x: f32, z: f32) {
    state().entity.target = [x as f64, 0.0, z as f64];
}

/// Put the entity's feet somewhere, for a still that has no time to walk it there. The evidence
/// says when a still used this; the tests never do.
#[no_mangle]
pub extern "C" fn civ_entity_place(x: f32, z: f32) {
    state().entity.feet = [x as f64, 0.0, z as f64];
    state().entity.target = [x as f64, 0.0, z as f64];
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
    state().yaw()
}

/// The one camera basis: four floats, forward x and z, then right x and z, for a yaw.
///
/// **The family's camera owns this.** `crate::camera::basis_for_yaw` is the function the page's
/// aim and `motion::wish_direction` both call, so W, S, A and D cannot disagree with the view. The
/// buffer is module-owned, like the brush and machine packs, so the page reads one place.
static mut CAMERA_BASIS: [f32; 4] = [0.0; 4];

#[no_mangle]
pub extern "C" fn civ_camera_basis(yaw: f32) -> *const f32 {
    let basis = crate::camera::basis_for_yaw(yaw as f64);
    unsafe {
        let slot = std::ptr::addr_of_mut!(CAMERA_BASIS);
        (*slot)[0] = basis.forward[0] as f32;
        (*slot)[1] = basis.forward[1] as f32;
        (*slot)[2] = basis.right[0] as f32;
        (*slot)[3] = basis.right[1] as f32;
        (*slot).as_ptr()
    }
}

#[no_mangle]
pub extern "C" fn civ_player_pitch() -> f32 {
    state().pitch()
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

/// The machines the world holds. `civilians_game_contract.md:1356`.
#[no_mangle]
pub extern "C" fn civ_machine_count() -> u32 {
    state().machines.list.len() as u32
}

/// The drawn machines: nine floats each — centre, half size, role, id, facing. The page reads
/// this every frame, so a position it draws is the position the core stepped.
static mut MACHINE_PACK: Vec<f32> = Vec::new();

#[no_mangle]
pub extern "C" fn civ_machine_pack() -> *const f32 {
    let pack = state().machines.pack();
    unsafe {
        MACHINE_PACK = pack;
        let slot = std::ptr::addr_of!(MACHINE_PACK);
        (*slot).as_ptr()
    }
}

#[no_mangle]
pub extern "C" fn civ_machine_pack_len() -> u32 {
    unsafe {
        let slot = std::ptr::addr_of!(MACHINE_PACK);
        (*slot).len() as u32
    }
}

/// A machine's name, by index: the identity this stage asks for.
#[no_mangle]
pub extern "C" fn civ_machine_name_ptr(i: u32) -> *const u8 {
    state()
        .machines
        .list
        .get(i as usize)
        .map(|m| m.name.as_ptr())
        .unwrap_or(std::ptr::null())
}

#[no_mangle]
pub extern "C" fn civ_machine_name_len(i: u32) -> u32 {
    state()
        .machines
        .list
        .get(i as usize)
        .map(|m| m.name.len() as u32)
        .unwrap_or(0)
}

/// The loudest sound in the world, for the page to play: 0 none, 1 a footstep, 2 a machine
/// working, 3 a door that shut. `civilians_game_contract.md:1325` basic spatial audio, `:374`
/// ambient sound, `:488` noise. The page places the source and the core says what it is.
#[no_mangle]
pub extern "C" fn civ_noise_kind() -> u32 {
    match state().noise() {
        None => 0,
        Some(n) if n.at == state().body.motion.feet => 1,
        Some(n) if n.loudness > 0.5 => 3,
        Some(_) => 2,
    }
}

#[no_mangle]
pub extern "C" fn civ_noise_x() -> f32 {
    state().noise().map(|n| n.at[0] as f32).unwrap_or(0.0)
}

#[no_mangle]
pub extern "C" fn civ_noise_z() -> f32 {
    state().noise().map(|n| n.at[2] as f32).unwrap_or(0.0)
}

#[no_mangle]
pub extern "C" fn civ_noise_loudness() -> f32 {
    state().noise().map(|n| n.loudness as f32).unwrap_or(0.0)
}

/// How many times a machine has stopped to look at a machine it knows: the relationship's visible
/// cost in the routine. `:1375`, `:1470`.
#[no_mangle]
pub extern "C" fn civ_greetings() -> u32 {
    state().machines.list.iter().map(|m| m.greetings).sum()
}

#[no_mangle]
pub extern "C" fn civ_solid_at(x: f32, y: f32, z: f32) -> u32 {
    if state().solid_at(x, y, z) {
        1
    } else {
        0
    }
}
