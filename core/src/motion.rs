//! The civilian's body: a colliding cylinder, moved by **the Squake model**.
//!
//! # What this file is
//!
//! This file used to hold this repository's own walk — a drag-plus-acceleration
//! controller with its own constants (`GRAVITY -18`, `WALK_SPEED 2.7`, an
//! exponential seek to speed, a four-rise stair retry). That was a third player
//! controller in the family, and `AGENTS.md:32` (the rule of three) does not allow a
//! third instance when a second one already exists. So this file is the family's
//! controller, ported from
//! `shploingus-clean/crates/voxel-client/src/motion.rs` (production half), which is
//! the Quake-style movement of the reference `polina4096/resquake` at `1169c96`
//! (Unlicense).
//!
//! The model is: build a wish direction from the input, multiply it by a base
//! speed, apply ground friction as a multiplication, then a Quake dot-product
//! acceleration (clamped so the wish speed is *exactly* reached), an air
//! acceleration capped on the **projection** of the velocity, gravity last, and a
//! jump that only exists while the key is held.
//!
//! # One tick of the reference is one step here
//!
//! The reference integrates on Minecraft's 20 Hz tick, and its constants are quoted
//! in that tick: `0.05` seconds, blocks-per-tick speeds and per-tick deltas. The
//! family runs one reference tick per step rather than re-deriving the model at
//! another rate, and this port keeps that: the reference's ground pair (friction
//! `× 0.6` per tick against an acceleration that saturates) has its equilibrium at
//! exactly the wish speed *because* of the discrete coupling.
//!
//! [`Player::advance`] banks the frame delta and spends it in whole steps, so the
//! trajectory is a function of how many steps have run, not of the frame rate — and
//! [`Player::interpolated_eye`] renders between the two most recent steps, so 20 Hz
//! physics does not look like 20 Hz stutter, and never moves the body.
//!
//! # The two seams the contract moved
//!
//! The family collides against an `i32` voxel grid through [`Solidity`]. This
//! repository's world is **brushes** — authored `f32` boxes, shrunk doors, ladders
//! with a kind (`core/src/world.rs`) — so the port replaces that one trait with
//! [`Collision`]: a cylinder query, a floor probe, a ceiling probe and a ladder
//! query, all answered by the brush world.
//!
//! The family's body is one fixed height. `contracts/civilians_game_contract.md:236`
//! puts "Ducts and vents" in the world and `:239` "Stairwells and ladders", so a
//! crouched body must fit under a duct and a body must climb a ladder. Hence
//! [`height_for`] (threaded through every collision call) and [`step`]'s `climb`
//! branch. Those are the only additions; no number was retuned.
//!
//! # The mechanics, on the record
//!
//! * **Bunnyhopping** — the jump key held on the ground means `onGroundForReal` is
//!   false, so the tick's friction is skipped entirely and the air rules run
//!   instead. A held key re-launches the body on every landing.
//! * **Trimping stays enabled**, the family's standing ruling (jump while sneaking
//!   with more than the base speed and the horizontal is traded for vertical).
//! * **Sharking** is ported whole, and is inert here: this facility has no water
//!   brush, so [`Collision::body_in_water`] answers `false`. The mechanism stays
//!   because it is part of the model, not because this world uses it.
//! * **Speed caps** — the reference's 544-threshold soft and hard caps exist and are
//!   inert at their own values, because its `uncappedBunnyhop` default (true)
//!   disables them.
//!
//! # One deliberate non-port
//!
//! The reference applies **two** 0.2 blocks/tick horizontal terms on a sprinting
//! jump: vanilla's own forward boost, and a mod term that is that same boost
//! negated. They cancel. A sprint jump therefore adds nothing here, as in the
//! reference.

/// The rate the player's motion is integrated at, in steps per second.
///
/// **The reference's tick.** The Squake model is defined on Minecraft's 20 Hz tick,
/// so one step is one reference tick.
pub const PLAYER_HZ: f64 = 20.0;
/// One player step, in seconds — one tick of the reference.
pub const PLAYER_STEP: f64 = 1.0 / PLAYER_HZ;

/// The largest frame delta the player's motion is banked over.
///
/// A frame that stalls for half a second cannot be integrated in one step. Clamped
/// rather than dropped, so a stall costs the player time instead.
pub const MAX_DT: f64 = 0.25;

/// Top walking speed, in metres per second.
///
/// **The reference's base speed**: Minecraft's 0.21585 blocks/tick × 20.
pub const WALK_SPEED: f64 = 4.317;

/// What sprinting multiplies [`WALK_SPEED`] by.
///
/// **The reference's sprint**, Minecraft's +30 % attribute boost.
pub const SPRINT_MULTIPLIER: f64 = 1.3;

/// The speed a sneaking body walks at, in metres per second.
///
/// **The reference's sneak**: `movementSpeed × 1.10` = 0.11 blocks/tick.
pub const SNEAK_SPEED: f64 = 2.2;

/// Upward speed a jump starts with, in metres per second.
///
/// **The reference's jump**, vanilla Minecraft's 0.42 blocks/tick × 20.
pub const JUMP_SPEED: f64 = 8.4;

/// Downward velocity one step adds, in metres per second per tick.
///
/// **The reference's gravity**: `−0.08` blocks/tick per tick. Applied *every* step,
/// on the ground as well as in the air, exactly as the reference does — the
/// collision cancels it on the next step, and a standing body's stored vertical
/// speed is therefore `GRAVITY_PER_TICK * AIR_RESISTANCE` and not zero.
pub const GRAVITY_PER_TICK: f64 = -1.6;

/// What the vertical velocity is multiplied by each step.
///
/// **The reference's air resistance**, verbatim: Minecraft's `0.98f` widened to
/// `f64` through resquake's own literal.
pub const AIR_RESISTANCE: f64 = 0.980_000_019_073_486_3;

/// The ground's slipperiness, per step. Friction is
/// `velocity *= slipperiness` — a multiplication, not a subtraction.
pub const SLIPPERINESS: f64 = 0.6;

/// The reference's ground acceleration.
///
/// `accelSpeed = ACCELERATION * wishspeed / slipperiness * PLAYER_STEP`, clamped to
/// the speed still missing, which is why the ground speed lands on the wish speed
/// *exactly*.
pub const ACCELERATION: f64 = 10.0;

/// The reference's air acceleration — the same 10.
pub const AIR_ACCELERATION: f64 = 10.0;

/// The most the air acceleration may move the velocity's **projection** in one step,
/// in metres per second. The wish speed used for the "speed still missing" test is
/// capped at this while the acceleration is computed from the uncapped wish speed:
/// that asymmetry is the whole of Quake air control.
pub const MAX_AIR_ACCELERATION: f64 = 1.0;

/// The factor that scales the ground acceleration by `1 / slipperiness³`.
///
/// **The reference's constant**, verbatim: `0.16277136`.
pub const SLIPPERINESS_ACCEL_FACTOR: f64 = 0.162_771_36;

/// Whether trimping is on. **The family's standing ruling, and it stays on.**
pub const TRIMPING_ENABLED: bool = true;

/// What a trimp multiplies the speed bonus into upward velocity by, and divides the
/// horizontal by. **The reference's `trimpMultiplier`**: 1.4.
pub const TRIMP_MULTIPLIER: f64 = 1.4;

/// Whether sharking is on. **The reference's default**, kept.
pub const SHARKING_ENABLED: bool = true;

/// How much horizontal speed is kept per step while sharking.
/// **The reference's `sharkingFriction`**: 0.995.
pub const SHARKING_FRICTION: f64 = 0.995;

/// What a downward vertical velocity is multiplied by when a held-jump body is about
/// to enter water. **The reference's `sharkingSurfaceTension`**: 0.8.
pub const SHARKING_SURFACE_TENSION: f64 = 0.8;

/// The horizontal speed at or above which sharking replaces sinking, in m/s.
/// **The reference's `0.078` blocks/tick**, converted.
pub const SHARK_MIN_SPEED: f64 = 1.56;

/// The horizontal speed above which sharking applies its friction, in m/s.
/// **The reference's `0.090` blocks/tick**, converted.
pub const SHARK_FRICTION_SPEED: f64 = 1.8;

/// The horizontal speed above which sharking uses the air acceleration, in m/s.
/// **The reference's `0.098` blocks/tick**, converted.
pub const SHARK_AIR_ACCEL_SPEED: f64 = 1.96;

/// The soft speed cap, as a multiple of the base speed. **The reference's**, 544.0 —
/// inert at its own value (`544 × 4.317 ≈ 2349 m/s`) and disabled outright by
/// [`UNCAPPED_BUNNYHOP`]. Kept because the mechanism is part of the model.
pub const SOFT_CAP_THRESHOLD: f64 = 544.0;

/// The hard speed cap, as a multiple of the base speed. **The reference's**, 544.0.
pub const HARD_CAP_THRESHOLD: f64 = 544.0;

/// How much of the speed over the soft cap survives, when the soft cap is on.
/// **The reference's `softCapDegen`**: 0.65.
pub const SOFT_CAP_DEGEN: f64 = 0.65;

/// Whether the caps are disabled, as the reference defaults them.
pub const UNCAPPED_BUNNYHOP: bool = true;

/// How high the eye sits above the player's feet, in metres.
///
/// **This repository's person, not the family's.** The family has 1.62 m; this
/// facility was authored around 1.66 m standing and 0.92 m crouched, and every
/// opening, duct and service gap in `core/src/level.rs` was sized against those, so
/// the eye stays where the geometry already is.
pub const EYE_HEIGHT: f64 = 1.66;

/// Where the eye sits when the body is sneaking, in metres — this repository's
/// crouched eye, for the same reason.
pub const SNEAK_EYE_HEIGHT: f64 = 0.92;

/// The body's height, feet to crown, in metres.
///
/// **This repository's body**, not the family's 1.8 m: the single-person assumption
/// the facility was authored against.
pub const BODY_HEIGHT: f64 = 1.78;

/// The body's height while sneaking, in metres.
///
/// The family keeps its collider at full height and moves only the eye; this world
/// has ducts (`contract_4.2` "Ducts and vents"), so the collider shrinks here. The
/// value is this repository's crouched height, which is what the duct interior was
/// carved to take.
pub const CROUCH_BODY_HEIGHT: f64 = 1.05;

/// The body's radius, in metres: a vertical cylinder rather than a box, because a
/// box catches on the corners of a stair step while walking diagonally along one.
pub const BODY_RADIUS: f64 = 0.28;

/// The tallest rise the body walks up without jumping, in metres.
///
/// **The family's ruled 0.55 m**: the horizontal move is retried this much higher
/// and, if it fits, the move is taken there and gravity settles the last few
/// centimetres. The facility's stair rise (0.36 m) is inside it.
pub const STEP_UP: f64 = 0.55;

/// The largest distance one collision substep may move the body, in metres.
///
/// **Derived, and it is a bound rather than a tuning value**: a substep that cannot
/// cross a voxel cannot pass through one, whatever the speed. Brushes here are not
/// one metre wide, so the bound is what it is in the family — conservative.
pub const SUBSTEP_M: f64 = 0.25;

/// How close to the floor counts as standing on it, in metres.
const GROUND_EPS: f64 = 1e-6;

/// Climb speed on a ladder, in metres per second.
///
/// Kept from this repository's previous controller, because the facility's
/// `KIND_LADDER` brushes were authored against it and `contract_4.2:239`
/// ("Stairwells and ladders") is a world feature, not a movement model.
pub const CLIMB_SPEED: f64 = 1.75;

/// What the player is asking for this step, in intent rather than in keys.
///
/// `forward` and `strafe` are in [-1, 1] before the diagonal normalisation, which is
/// what stops walking forward-and-right being 41 % faster than walking forward.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wish {
    /// Along the direction the camera faces: `+1` forward, `-1` back.
    pub forward: f64,
    /// To the camera's right: `+1` right, `-1` left.
    pub strafe: f64,
    /// Held: sneak, at [`SNEAK_SPEED`] — and the key trimping wants.
    pub sneak: bool,
    /// Held: run rather than walk.
    pub sprint: bool,
    /// Held: jump. **Held, not pressed**: the reference's jump has no cooldown, and
    /// holding it is bunnyhopping.
    pub jump: bool,
}

impl Wish {
    /// A wish that asks for nothing, so a still player still has friction.
    pub const STILL: Wish = Wish {
        forward: 0.0,
        strafe: 0.0,
        sneak: false,
        sprint: false,
        jump: false,
    };
}

/// Where the body is and how it is moving.
///
/// The **feet**, not the eye: the eye is derived, because a stored eye and a stored
/// body are two sources of truth for one fact.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// The body's feet, in world metres.
    pub feet: [f64; 3],
    /// Metres per second on each axis.
    pub velocity: [f64; 3],
    /// Whether the feet are resting on something this step.
    pub grounded: bool,
}

impl Motion {
    /// A body standing on `feet`, at rest.
    pub fn standing(feet: [f64; 3]) -> Self {
        Motion {
            feet,
            velocity: [0.0; 3],
            grounded: true,
        }
    }
}

/// The standing eye, in world metres: [`EYE_HEIGHT`] above the feet.
#[allow(dead_code)]
pub fn eye(feet: [f64; 3]) -> [f64; 3] {
    eye_for(feet, false)
}

/// The eye for a pose: [`EYE_HEIGHT`] standing, [`SNEAK_EYE_HEIGHT`] sneaking.
pub fn eye_for(feet: [f64; 3], sneaking: bool) -> [f64; 3] {
    let height = if sneaking {
        SNEAK_EYE_HEIGHT
    } else {
        EYE_HEIGHT
    };
    [feet[0], feet[1] + height, feet[2]]
}

/// The body's collision height for a pose.
///
/// This is the one place the two heights are related, so the crouched collider and
/// the crouched eye cannot drift apart.
pub fn height_for(sneaking: bool) -> f64 {
    if sneaking {
        CROUCH_BODY_HEIGHT
    } else {
        BODY_HEIGHT
    }
}

/// The body as a cylinder, in the form the world is asked about it.
///
/// One value rather than four arguments, so a collision call cannot pass the height
/// of one pose with the feet of another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub x: f64,
    pub z: f64,
    pub y_lo: f64,
    pub y_hi: f64,
}

/// Whether the body's cylinder blocks movement, where the floor and the ceiling are,
/// and what is climbable.
///
/// A trait rather than a direct call into the world so this file does not depend on
/// the brush representation, and so the world is the only place the geometry is
/// asked. The family's [`Solidity`] is a voxel grid; this world is brushes, so the
/// questions are the four the movement actually makes.
pub trait Collision {
    /// Whether any solid brush overlaps a cylinder of [`BODY_RADIUS`] between
    /// `y_lo` and `y_hi`. Touching is **not** an overlap, so a body resting exactly
    /// on a surface is not reported as inside it.
    fn body_hits(&self, body: Body) -> bool;

    /// The highest solid surface at or below `from_y` under the disc.
    fn floor_under(&self, x: f64, z: f64, from_y: f64) -> Option<f64>;

    /// The lowest solid underside at or above `from_y` over the disc.
    fn ceiling_over(&self, x: f64, z: f64, from_y: f64) -> Option<f64>;

    /// Whether any water volume overlaps the body.
    ///
    /// Defaults to `false`: this facility has no water brush, and a body that says
    /// "no water" keeps the shark branch inert without a special case.
    fn body_in_water(&self, _body: Body) -> bool {
        false
    }

    /// The climbable range of the ladder the body is on, if any: `[bottom, top]`.
    fn ladder(&self, _feet: [f64; 3]) -> Option<[f64; 2]> {
        None
    }
}

/// Whether a body of `height` standing on `feet` fits where it is.
pub fn clear(world: &impl Collision, feet: [f64; 3], height: f64) -> bool {
    !world.body_hits(Body {
        x: feet[0],
        z: feet[2],
        y_lo: feet[1],
        y_hi: feet[1] + height,
    })
}

/// The player's motion, with the accumulator that makes it frame-rate independent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    /// Where the body is.
    pub motion: Motion,
    /// The body as it was before the most recent step.
    ///
    /// The other end of the interval [`Player::interpolated_eye`] draws between.
    /// Presentation only — nothing reads this back into the motion.
    pub previous: Motion,
    /// Whether the most recent **step** ran with the sneak key held.
    ///
    /// Part of the pose (it is what [`SNEAK_EYE_HEIGHT`] hangs on), and updated only
    /// when a step runs — so the drawn eye follows the body's tick and not the frame
    /// rate, exactly as the position does.
    pub sneaking: bool,
    /// Whether the step before that one did: the other end of the drawn crouch.
    pub previous_sneaking: bool,
    /// Unspent seconds, banked from frames that arrived faster than [`PLAYER_STEP`].
    pub banked_s: f64,
}

impl Player {
    /// A player whose body is standing on `feet`.
    pub fn new(feet: [f64; 3]) -> Self {
        let motion = Motion::standing(feet);
        Player {
            motion,
            previous: motion,
            sneaking: false,
            previous_sneaking: false,
            banked_s: 0.0,
        }
    }

    /// The eye at the **last step**, in world metres — the physics number, in the
    /// pose that step ran with.
    pub fn eye(&self) -> [f64; 3] {
        eye_for(self.motion.feet, self.sneaking)
    }

    /// The eye the frame is **drawn** at: between the two most recent steps.
    ///
    /// The bank fires a step once half a step has arrived (rounding to nearest), so
    /// the newest state is on average half a step ahead of the wall clock; adding
    /// that half step puts the drawn eye on the wall clock without ever drawing past
    /// the newest step, which is why this interpolates and does not extrapolate.
    pub fn interpolated_eye(&self) -> [f64; 3] {
        let alpha = (self.banked_s / PLAYER_STEP + 0.5).clamp(0.0, 1.0);
        let mut feet = [0.0; 3];
        for (axis, out) in feet.iter_mut().enumerate() {
            let (from, to) = (self.previous.feet[axis], self.motion.feet[axis]);
            *out = from + (to - from) * alpha;
        }
        // The **pose's height is interpolated too**, so a crouch eases over a step
        // rather than snapping the drawn eye down in one frame.
        let from = if self.previous_sneaking {
            SNEAK_EYE_HEIGHT
        } else {
            EYE_HEIGHT
        };
        let to = if self.sneaking {
            SNEAK_EYE_HEIGHT
        } else {
            EYE_HEIGHT
        };
        [feet[0], feet[1] + from + (to - from) * alpha, feet[2]]
    }

    /// Bank a frame's delta and spend it in whole [`PLAYER_STEP`]s.
    ///
    /// A non-finite or non-positive delta banks nothing: a frame that reports
    /// negative elapsed time is a bug, and a clamp would turn it into plausible
    /// movement. Steps are **rounded to the nearest** whole step rather than
    /// truncated, so a second of walking does not differ by one step's travel purely
    /// because of the frame rate. The leftover carries.
    pub fn advance(&mut self, wish: &Wish, yaw_rad: f64, dt_s: f64, world: &impl Collision) {
        if !dt_s.is_finite() || dt_s <= 0.0 {
            return;
        }
        self.banked_s = (self.banked_s + dt_s.min(MAX_DT)).min(MAX_DT);
        while self.banked_s + PLAYER_STEP * 0.5 >= PLAYER_STEP {
            self.banked_s -= PLAYER_STEP;
            self.previous = self.motion;
            self.previous_sneaking = self.sneaking;
            self.sneaking = wish.sneak;
            step(&mut self.motion, wish, yaw_rad, world);
        }
    }
}

/// Advance one body by exactly one reference tick.
///
/// The only function in this file that moves anything. The order is the reference's:
/// the wish direction first, the ladder, the jump, then water, then ground-or-air,
/// then the move — and **gravity last**, applied even when grounded.
pub fn step(m: &mut Motion, wish: &Wish, yaw_rad: f64, world: &impl Collision) {
    let height = height_for(wish.sneak);
    let (wish_x, wish_z) = wish_direction(wish, yaw_rad);
    let moving = wish.forward != 0.0 || wish.strafe != 0.0;
    let wishspeed = if moving { base_speed(wish) } else { 0.0 };

    // A ladder owns the vertical axis, so it is asked before the jump: a body on a
    // ladder is not falling, and neither the jump nor gravity has anything to say
    // about its height.
    // **The top is an exit, not a perch.** `civilians_game_contract.md:239` puts
    // ladders in the world as a connection between layers, so a body at the top that
    // asks to go forward must leave the ladder at the speed it walks. Before this, the
    // ladder branch kept the body for as long as the query answered: the climb's
    // friction and its zero gravity stayed on, and the walk onto the floor above was a
    // fraction of a walk. The branch is skipped while the feet are at the top and the
    // wish is forward, so the ground and air rules below run instead — the same rule a
    // body standing on a floor gets. Pressing back still climbs down, because that wish
    // is not an exit.
    if let Some(range) = world.ladder(m.feet) {
        // The ladder holds the body only while the feet are below its top, or while
        // the wish has no horizontal part. At or above the top with a horizontal wish the
        // body leaves at walking speed: `civilians_game_contract.md:239` makes a ladder
        // a connection between layers, so the top is an exit and not a perch. The test
        // is on the horizontal wish, not on the sign of `wish.forward`, because that
        // sign is the caller's convention and a release rule must not depend on it.
        let horizontal = wish_x != 0.0 || wish_z != 0.0;
        let holds_the_body = m.feet[1] < range[1] - 0.02 || !horizontal;
        if holds_the_body {
            climb(m, wish, wishspeed, wish_x, wish_z, range, height, world);
            return;
        }
    }

    // The jump key *held* is not the ground, even while the body is standing on it:
    // this is the whole friction skip that makes bunnyhopping work.
    let on_ground_for_real = m.grounded && !wish.jump;

    if wish.jump && m.grounded {
        jump(m, wish);
    }

    let sharking = SHARKING_ENABLED
        && world.body_in_water(Body {
            x: m.feet[0],
            z: m.feet[2],
            y_lo: m.feet[1],
            y_hi: m.feet[1] + height,
        })
        && wish.jump
        && world
            .ceiling_over(m.feet[0], m.feet[2], m.feet[1] + height)
            .is_none()
        && horizontal_speed(m.velocity) >= SHARK_MIN_SPEED;
    if sharking {
        // The reference's shark branch does its own move and skips gravity; a body
        // at the surface is never pulled under it.
        shark(m, wishspeed, wish_x, wish_z, height, world);
        return;
    }

    if on_ground_for_real {
        // Friction is a multiplication by the surface's slipperiness, and it runs
        // whether or not the player is asking to move.
        let slip = SLIPPERINESS;
        m.velocity[0] *= slip;
        m.velocity[2] *= slip;
        if wishspeed != 0.0 {
            let acceleration = ACCELERATION * (SLIPPERINESS_ACCEL_FACTOR / (slip * slip * slip));
            accelerate(m, wishspeed, wish_x, wish_z, acceleration, slip);
        }
    } else {
        air_accelerate(m, wishspeed, wish_x, wish_z, AIR_ACCELERATION);
        // Surface tension: a held-jump body falling *into* water is slowed before it
        // enters, which is what makes sharking an entry and not an accident.
        if SHARKING_SURFACE_TENSION > 0.0
            && wish.jump
            && m.velocity[1] < 0.0
            && falling_into_water(world, m, height)
        {
            m.velocity[1] *= SHARKING_SURFACE_TENSION;
        }
    }

    move_body(m, height, world);
    gravity(m);
}

/// The camera's own basis for a yaw, in world metres: forward `(x, z)` and right `(x, z)`.
///
/// **There is one basis.** `src/main.ts::placeCamera` aims the page's camera with these two
/// vectors, through `civ_camera_basis`, and [`wish_direction`] builds the walk from the same two.
/// A second copy of sine and cosine is what let W and S point backwards after A and D were fixed:
/// each fix moved one axis of a basis the other copy did not share.
pub struct CameraBasis {
    pub forward: [f64; 2],
    pub right: [f64; 2],
}

/// The camera basis at a yaw: forward `(sin yaw, cos yaw)`, right `(-cos yaw, sin yaw)`.
///
/// This is the page's camera exactly — its look-at target is `eye + forward`, and with the world
/// up its screen-right is `forward × up`, which is `(-cos yaw, 0, sin yaw)`. The two are square,
/// so a forgetful of one sign cannot pass unnoticed.
pub fn camera_basis(yaw_rad: f64) -> CameraBasis {
    let (sin_yaw, cos_yaw) = yaw_rad.sin_cos();
    CameraBasis {
        forward: [sin_yaw, cos_yaw],
        right: [-cos_yaw, sin_yaw],
    }
}

/// The unit wish direction in world space, from the input and the camera basis at that yaw.
///
/// The reference normalises the input so a diagonal is not faster; below unit length
/// it is scaled **up** to the unit circle (its `if speed < 1.0 { 1.0 }`), which is
/// what makes a slight diagonal a full-speed diagonal.
///
/// The direction is built from [`camera_basis`] and nothing else: W is the camera's forward, D
/// its right, and there is no second pair of signs to disagree with.
pub fn wish_direction(wish: &Wish, yaw_rad: f64) -> (f64, f64) {
    let length_sq = wish.forward * wish.forward + wish.strafe * wish.strafe;
    let scale = if length_sq <= 0.0 {
        1.0
    } else {
        let length = length_sq.sqrt();
        if length < 1.0 {
            1.0
        } else {
            1.0 / length
        }
    };
    let forward = wish.forward * scale;
    let strafe = wish.strafe * scale;
    let basis = camera_basis(yaw_rad);
    (
        forward * basis.forward[0] + strafe * basis.right[0],
        forward * basis.forward[1] + strafe * basis.right[1],
    )
}

/// The speed the wish is asking for, in m/s.
fn base_speed(wish: &Wish) -> f64 {
    if wish.sneak {
        SNEAK_SPEED
    } else if wish.sprint {
        WALK_SPEED * SPRINT_MULTIPLIER
    } else {
        WALK_SPEED
    }
}

/// The speed trimping measures excess against, and the caps scale: **sprint-aware,
/// sneak-blind** — exactly the reference's `getBaseSpeedMax`.
fn base_max_speed(wish: &Wish) -> f64 {
    if wish.sprint {
        WALK_SPEED * SPRINT_MULTIPLIER
    } else {
        WALK_SPEED
    }
}

/// Horizontal speed, in m/s.
fn horizontal_speed(velocity: [f64; 3]) -> f64 {
    (velocity[0] * velocity[0] + velocity[2] * velocity[2]).sqrt()
}

/// The jump, and everything the reference hangs off it.
///
/// **No sprint-jump boost is added, and that is the port of two 0.2 blocks/tick
/// terms that cancel in the reference.** What remains is the vertical launch, the
/// soft cap, trimping, and the hard cap.
fn jump(m: &mut Motion, wish: &Wish) {
    m.velocity[1] = JUMP_SPEED;
    let speed = horizontal_speed(m.velocity);
    let max_base = base_max_speed(wish);
    apply_soft_cap(m, max_base, speed);
    let trimmed = try_trimp(m, wish, max_base);
    if !trimmed {
        apply_hard_cap(m, max_base);
    }
}

/// Trade horizontal speed for vertical, when a sneaking body jumps faster than its
/// base speed allows.
///
/// **The reference's trimp, on the ruling that it stays enabled.** The bonus
/// saturates at twice the base speed, the horizontal is divided by
/// [`TRIMP_MULTIPLIER`], and the vertical is *set* — not added — to
/// `bonus * speed * multiplier`, which is why a trimp overrides the jump rather than
/// stacking on it.
fn try_trimp(m: &mut Motion, wish: &Wish, max_base_speed: f64) -> bool {
    if !TRIMPING_ENABLED || !wish.sneak {
        return false;
    }
    let speed = horizontal_speed(m.velocity);
    if speed <= max_base_speed {
        return false;
    }
    let bonus = (speed / max_base_speed * 0.5).min(1.0);
    if TRIMP_MULTIPLIER > 0.0 {
        let inverse = 1.0 / TRIMP_MULTIPLIER;
        m.velocity[0] *= inverse;
        m.velocity[2] *= inverse;
        m.velocity[1] = bonus * speed * TRIMP_MULTIPLIER;
    }
    true
}

/// The multiplier the reference's soft cap applies to a speed over the soft cap.
fn degenerated_speed(speed: f64, cap: f64, degen: f64) -> f64 {
    if speed > cap && degen != 1.0 {
        ((speed - cap) * degen + cap) / speed
    } else {
        1.0
    }
}

/// The reference's soft cap, applied on a jump. Inert while [`UNCAPPED_BUNNYHOP`].
fn apply_soft_cap(m: &mut Motion, base_speed: f64, speed: f64) {
    let (percent, degen) = if UNCAPPED_BUNNYHOP {
        (1.0, 1.0)
    } else {
        (SOFT_CAP_THRESHOLD, SOFT_CAP_DEGEN)
    };
    let multiplier = degenerated_speed(speed, base_speed * percent, degen);
    m.velocity[0] *= multiplier;
    m.velocity[2] *= multiplier;
}

/// The reference's hard cap, applied when a jump was **not** a trimp.
fn apply_hard_cap(m: &mut Motion, base_speed: f64) {
    let cap = if UNCAPPED_BUNNYHOP {
        f64::INFINITY
    } else {
        base_speed * HARD_CAP_THRESHOLD
    };
    let speed = horizontal_speed(m.velocity);
    if speed > cap && cap != 0.0 {
        let multiplier = cap / speed;
        m.velocity[0] *= multiplier;
        m.velocity[2] *= multiplier;
    }
}

/// The reference's ground acceleration: a dot-product seek of the wish speed.
///
/// `accelSpeed` is computed from the wish speed and the slipperiness and then
/// **clamped to the speed still missing**, so the seek cannot overshoot.
fn accelerate(
    m: &mut Motion,
    wishspeed: f64,
    wish_x: f64,
    wish_z: f64,
    acceleration: f64,
    slipperiness: f64,
) {
    let current = m.velocity[0] * wish_x + m.velocity[2] * wish_z;
    let add_speed = wishspeed - current;
    if add_speed <= 0.0 {
        return;
    }
    let accel_speed = (acceleration * wishspeed / slipperiness * PLAYER_STEP).min(add_speed);
    m.velocity[0] += accel_speed * wish_x;
    m.velocity[2] += accel_speed * wish_z;
}

/// The reference's air acceleration, and the reason strafe-jumping gains speed.
///
/// The wish speed used to test whether anything is missing is capped at
/// [`MAX_AIR_ACCELERATION`], while `accelSpeed` is computed from the **uncapped**
/// wish speed.
fn air_accelerate(m: &mut Motion, wishspeed_initial: f64, wish_x: f64, wish_z: f64, accel: f64) {
    let wishspeed = wishspeed_initial.min(MAX_AIR_ACCELERATION);
    let current = m.velocity[0] * wish_x + m.velocity[2] * wish_z;
    let add_speed = wishspeed - current;
    if add_speed <= 0.0 {
        return;
    }
    let accel_speed = (accel * wishspeed_initial * PLAYER_STEP).min(add_speed);
    m.velocity[0] += accel_speed * wish_x;
    m.velocity[2] += accel_speed * wish_z;
}

/// The reference's shark: friction, acceleration, its own move, and **never down**.
fn shark(
    m: &mut Motion,
    wishspeed: f64,
    wish_x: f64,
    wish_z: f64,
    height: f64,
    world: &impl Collision,
) {
    let speed = horizontal_speed(m.velocity);
    if speed > SHARK_FRICTION_SPEED {
        m.velocity[0] *= SHARKING_FRICTION;
        m.velocity[2] *= SHARKING_FRICTION;
    }
    if speed > SHARK_AIR_ACCEL_SPEED {
        air_accelerate(m, wishspeed, wish_x, wish_z, AIR_ACCELERATION);
    } else {
        accelerate(m, wishspeed, wish_x, wish_z, ACCELERATION, 1.0);
    }
    move_body(m, height, world);
    if m.velocity[1] < 0.0 {
        m.velocity[1] = 0.0;
    }
}

/// Climb a ladder: the ladder owns the height, the ordinary slide owns the rest.
///
/// The one branch this port adds, because `contract_4.2:239` ("Stairwells and
/// ladders") puts ladders in the world and the family has none. It is written in the
/// family's terms: the ground's friction-and-acceleration pair for the horizontal
/// (so a body can still step off at the top), the ladder's own speed for the
/// vertical, and **no gravity** — a body on a ladder is supported, exactly as a
/// sharking body is.
///
/// `wish.forward` is the camera's forward, because the one basis is `camera_basis` on both
/// sides of the seam, so forward is up the ladder: pressing W climbs.
fn climb(
    m: &mut Motion,
    wish: &Wish,
    wishspeed: f64,
    wish_x: f64,
    wish_z: f64,
    range: [f64; 2],
    height: f64,
    world: &impl Collision,
) {
    let [bottom, top] = range;
    let up = wish.forward;

    m.velocity[1] = 0.0;
    m.grounded = false;

    // While climbing up, forward is height and nothing else: the horizontal wish is
    // only what is left of it, which is what lets the body step off at the top or
    // the bottom.
    let (wx, wz) = if up > 0.0 && m.feet[1] < top - 0.02 {
        (0.0, 0.0)
    } else {
        (wish_x, wish_z)
    };
    let speed = if wish.sneak { SNEAK_SPEED } else { wishspeed.max(0.0) };
    let slip = SLIPPERINESS;
    m.velocity[0] *= slip;
    m.velocity[2] *= slip;
    if speed > 0.0 {
        let acceleration = ACCELERATION * (SLIPPERINESS_ACCEL_FACTOR / (slip * slip * slip));
        accelerate(m, speed, wx, wz, acceleration, slip);
    }

    let target = (m.feet[1] + up * CLIMB_SPEED * PLAYER_STEP).clamp(bottom, top);
    if target != m.feet[1] {
        move_vertical(m, target - m.feet[1], height, world);
    }
    move_body(m, height, world);
}

/// Integrate the velocity through the collision, in substeps no longer than
/// [`SUBSTEP_M`] — which is what makes tunnelling impossible rather than unlikely.
fn move_body(m: &mut Motion, height: f64, world: &impl Collision) {
    let travel = m.velocity[0]
        .abs()
        .max(m.velocity[1].abs())
        .max(m.velocity[2].abs())
        * PLAYER_STEP;
    let substeps = (travel / SUBSTEP_M).ceil().max(1.0) as usize;
    let sub_dt = PLAYER_STEP / substeps as f64;
    for _ in 0..substeps {
        // Horizontal first, then vertical, so that a body which walks into a wall
        // is stopped by the wall rather than being lifted over it by the floor.
        move_horizontal(m, 0, m.velocity[0] * sub_dt, height, world);
        move_horizontal(m, 2, m.velocity[2] * sub_dt, height, world);
        move_vertical(m, m.velocity[1] * sub_dt, height, world);
    }
}

/// The reference's gravity, and the last thing a step does.
///
/// Applied on the ground as well as in the air, exactly as the reference applies it:
/// a standing body's vertical speed after a step is `GRAVITY_PER_TICK *
/// AIR_RESISTANCE`, and the next step's collision cancels it.
fn gravity(m: &mut Motion) {
    m.velocity[1] = (m.velocity[1] + GRAVITY_PER_TICK) * AIR_RESISTANCE;
}

/// Move on one horizontal axis, with the step-up retry.
fn move_horizontal(m: &mut Motion, axis: usize, amount: f64, height: f64, world: &impl Collision) {
    if amount == 0.0 {
        return;
    }
    let feet = m.feet;
    let mut flat = feet;
    flat[axis] += amount;
    if !disc_hits(world, flat[0], flat[2], flat[1], flat[1] + height) {
        m.feet = flat;
        // Walking off a ledge ends the grounding: the floor under the new position
        // is no longer under the feet.
        if let Some(floor) = world.floor_under(m.feet[0], m.feet[2], m.feet[1]) {
            m.grounded = m.grounded && (m.feet[1] - floor).abs() < GROUND_EPS;
        } else {
            m.grounded = false;
        }
        return;
    }

    // Blocked at this height. Retry standing [`STEP_UP`] higher: if the body fits
    // there, the move is taken *at the raised height* and gravity settles the last
    // few centimetres. That is what makes the step smooth — the alternative, moving
    // the body to the top of the ledge outright, is a teleport.
    let mut raised = flat;
    raised[1] = feet[1] + STEP_UP;
    if !disc_hits(world, raised[0], raised[2], raised[1], raised[1] + height) {
        m.feet = raised;
        m.grounded = false;
        m.velocity[1] = 0.0;
        return;
    }

    // Blocked outright. **The reference clips the axis move at the surface it meets**:
    // its swept box stops flush against the wall and the body rests there. This port
    // discarded the whole amount instead, so a body came to rest one sweep short of
    // the surface and stayed there for ever. Measured 2026-12-10 on the gallery wall
    // (`civilians_game_contract.md:239`, the ladder's landing): the wall face is at
    // z=-13.700, the disc radius is 0.28, so the flush centre is z=-13.420; the body
    // sat at z=-13.370 with a 0.05 m sweep, which lands exactly on the face, was
    // refused, and never closed the last 0.05 m. The amount is bisected to the largest
    // collision-free fraction, which is the clipped move the reference takes.
    let mut lo = 0.0;
    let mut hi = 1.0;
    for _ in 0..6 {
        let mid = 0.5 * (lo + hi);
        let mut probe = feet;
        probe[axis] += amount * mid;
        if disc_hits(world, probe[0], probe[2], probe[1], probe[1] + height) {
            hi = mid;
        } else {
            lo = mid;
            m.feet = probe;
        }
    }
    if lo > 0.0 {
        if let Some(floor) = world.floor_under(m.feet[0], m.feet[2], m.feet[1]) {
            m.grounded = m.grounded && (m.feet[1] - floor).abs() < GROUND_EPS;
        } else {
            m.grounded = false;
        }
        return;
    }

    // Not even the smallest fraction fits: stay put and stop pushing into it, so the
    // body does not accumulate velocity against a wall it cannot pass.
    m.velocity[axis] = 0.0;
}

/// Move vertically, against the floor below and the ceiling above.
///
/// The floor is probed from the **feet** and the ceiling from the **crown**, where
/// the family probes from the destination in both cases. That is the brush seam and
/// not a tuning change: voxel surfaces sit on the integer lattice, so the family's
/// "scan the destination's voxel" finds a surface the body is about to cross, while
/// a brush top can be anywhere inside that voxel and would be missed.
fn move_vertical(m: &mut Motion, amount: f64, height: f64, world: &impl Collision) {
    let [x, _, z] = m.feet;
    let target = m.feet[1] + amount;
    if amount <= 0.0 {
        match world.floor_under(x, z, m.feet[1]) {
            Some(floor) if target <= floor => {
                m.feet[1] = floor;
                m.velocity[1] = 0.0;
                m.grounded = true;
            }
            _ => {
                m.feet[1] = target;
                m.grounded = false;
            }
        }
    } else if let Some(ceiling) = world.ceiling_over(x, z, m.feet[1] + height) {
        let highest = ceiling - height;
        if target >= highest {
            m.feet[1] = highest;
            // Left as zero rather than reversed: the body is against a ceiling and
            // gravity takes it from here, which is the same rule a jump has.
            m.velocity[1] = 0.0;
        } else {
            m.feet[1] = target;
        }
        m.grounded = false;
    } else {
        m.feet[1] = target;
        // **A body that moved up is not on the ground**: a jump that left the flag
        // set would let the next tick's ground friction bite in mid-air.
        m.grounded = false;
    }
}

/// Whether the body's cylinder overlaps any solid brush.
fn disc_hits(world: &impl Collision, x: f64, z: f64, y_lo: f64, y_hi: f64) -> bool {
    world.body_hits(Body {
        x,
        z,
        y_lo,
        y_hi,
    })
}

/// Whether the body, **offset by one step's travel**, would enter water — the
/// reference's `containsFluid(boundingBox.offset(velocity))`.
fn falling_into_water(world: &impl Collision, m: &Motion, height: f64) -> bool {
    let dx = m.velocity[0] * PLAYER_STEP;
    let dy = m.velocity[1] * PLAYER_STEP;
    let dz = m.velocity[2] * PLAYER_STEP;
    world.body_in_water(Body {
        x: m.feet[0] + dx,
        z: m.feet[2] + dz,
        y_lo: m.feet[1] + dy,
        y_hi: m.feet[1] + dy + height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// A floor and nothing else: solid at or below one height, everywhere. The height is
    /// a `Cell` so a test can raise it without rebuilding the world.
    struct Floor {
        top: Cell<i32>,
    }

    impl Collision for Floor {
        fn body_hits(&self, body: Body) -> bool {
            body.y_lo < (self.top.get() + 1) as f64
        }
        fn floor_under(&self, _x: f64, _z: f64, from_y: f64) -> Option<f64> {
            let top = (self.top.get() + 1) as f64;
            if from_y + 1e-9 >= top {
                Some(top)
            } else {
                None
            }
        }
        fn ceiling_over(&self, _x: f64, _z: f64, _from_y: f64) -> Option<f64> {
            None
        }
    }

    const FORWARD: Wish = Wish {
        forward: 1.0,
        ..Wish::STILL
    };

    /// **The drawn eye is between the two most recent steps.** This is the reading the page
    /// was missing: physics moves on a whole step, and the frame draws the interval, so the
    /// movement is smooth at any frame rate and the body is never moved to fake it.
    #[test]
    fn the_drawn_eye_is_between_the_two_most_recent_steps() {
        let world = Floor { top: Cell::new(0) };
        let mut p = Player::new([0.5, 1.0, 0.5]);
        // Two whole steps, so the body has an interval to draw between.
        for _ in 0..2 {
            p.advance(&FORWARD, 0.0, PLAYER_STEP, &world);
        }
        let stepped = p.motion.feet[2];
        assert!(
            p.interpolated_eye()[2] > p.previous.feet[2] + 1e-6,
            "the drawn eye is inside the interval, past the step before"
        );
        assert!(
            p.interpolated_eye()[2] < stepped + 1e-12,
            "the drawn eye never draws past the newest step"
        );
        // A quarter of a step arrives: the bank does not fire, so the physics holds, and
        // the drawn eye walks the rest of the interval on the wall clock.
        let drawn_before = p.interpolated_eye()[2];
        p.advance(&FORWARD, 0.0, PLAYER_STEP * 0.25, &world);
        assert!(
            (p.motion.feet[2] - stepped).abs() < 1e-12,
            "the physics eye moves only on a whole step"
        );
        assert!(
            p.interpolated_eye()[2] > drawn_before + 1e-6,
            "the drawn eye advances between steps, which is the smoothness"
        );
    }

    /// **One second is one second at any frame rate.** The accumulator spends whole steps, so
    /// 144 frames of 1/144 s and 60 frames of 1/60 s walk the same distance.
    #[test]
    fn the_walk_covers_the_same_ground_at_two_frame_rates() {
        let world = Floor { top: Cell::new(0) };
        let mut fast = Player::new([0.5, 1.0, 0.5]);
        let mut slow = Player::new([0.5, 1.0, 0.5]);
        for _ in 0..144 {
            fast.advance(&FORWARD, 0.0, 1.0 / 144.0, &world);
        }
        for _ in 0..60 {
            slow.advance(&FORWARD, 0.0, 1.0 / 60.0, &world);
        }
        let a = fast.motion.feet[2];
        let b = slow.motion.feet[2];
        assert!((a - b).abs() < 1e-9, "144 Hz walked {a} m, 60 Hz walked {b} m");
    }
}
