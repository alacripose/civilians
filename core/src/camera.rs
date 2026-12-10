//! The camera, ported from the family's own.
//!
//! # Where every number and every line comes from
//!
//! Family source: `shploingus-clean/crates/voxel-client/src/camera.rs`, crate `voxel-client`:
//!
//! * `Camera::standard` (its line 176) — the first-person camera: yaw 0 looks down `+Z`, 70°
//!   vertical field, 0.1 m near plane.
//! * `Camera::forward` (line 186) — `(sin yaw · cos pitch, sin pitch, cos yaw · cos pitch)`.
//! * `Camera::basis` (line 194) — `right = world_up × forward`, `up = forward × right`, with
//!   `MAX_PITCH_RAD` applied at the read so a raw pitch still gives a usable basis.
//! * `MAX_PITCH_RAD` (line 78) — 1.569 051 2 rad, 89.9°, a platform bound and not a design one.
//! * The look, `crates/shploingus/src/main.rs:2951-2954` — `yaw += dx · LOOK_RAD_PER_MOTION_UNIT`,
//!   `pitch` clamped at `MAX_PITCH_RAD`, with `LOOK_RAD_PER_MOTION_UNIT` at that file's line 321.
//!
//! Civilians keeps no second camera, no second basis and no second look: `World` stores one of
//! these, the page aims through [`basis_for_yaw`], the movement builds its wish from
//! [`basis_for_yaw`], and the door in reach asks the same function.
//!
//! # The handedness, measured rather than assumed
//!
//! The family's `basis` builds `right = up × forward`; at yaw 0 that is `+X`. Its own test asserts
//! `right × up == forward`, so `(right, up, forward)` is a right-handed triple — and
//! `view_projection` then builds the view from `[right, up, -forward]`, whose determinant is
//! **-1**. That view is a mirror, so in the family's frame `+X` is what the player sees on the
//! right of the screen.
//!
//! This page draws through three, whose view is a proper rotation (determinant +1), so at yaw 0
//! the screen's right is `-X`. Same forward, same up, and the screen-right axis negated:
//! [`Camera::basis`] returns the family's own reading verbatim, [`screen_basis`] returns what this
//! renderer puts on the right of the screen, and the movement uses the screen one so that D is
//! where the player sees its right. The negation is the mirror and nothing else; a test pins both.

/// 89.9° — the family's `MAX_PITCH_RAD` (`camera.rs:78`): a look-at basis is undefined when the
/// view is parallel to up, so the pitch stops short of the pole.
pub const MAX_PITCH_RAD: f64 = 1.569_051_2;

/// Radians of turn per unit of pointer motion — the family's constant
/// (`shploingus/src/main.rs:321`).
pub const LOOK_RAD_PER_MOTION_UNIT: f64 = 0.0022;

/// A camera with a yaw/pitch orientation, in metres: the family's `Camera`, minus the projection
/// variants this facility does not use (its lens is one 70° perspective frame).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// Eye position in world metres.
    pub position_m: [f64; 3],
    /// Rotation about +Y. `0.0` looks down `+Z`, and it accumulates without a wrap.
    pub yaw_rad: f64,
    /// Positive looks up, clamped to [`MAX_PITCH_RAD`].
    pub pitch_rad: f64,
    /// Rotation about the view direction: the family's drawn-camera roll. The player's own look
    /// never writes it.
    pub roll_rad: f64,
    /// Vertical field of view.
    pub fov_y_rad: f64,
    pub near_m: f64,
    pub far_m: f64,
}

/// The two horizontal axes of the camera at a yaw: forward and right, in `(x, z)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Basis {
    pub forward: [f64; 2],
    pub right: [f64; 2],
}

impl Camera {
    /// The first-person camera the family starts with, with this facility's far plane.
    pub fn standard(position_m: [f64; 3], far_m: f64) -> Self {
        Camera {
            position_m,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
            roll_rad: 0.0,
            fov_y_rad: 70f64.to_radians(),
            near_m: 0.1,
            far_m,
        }
    }

    /// Unit direction the camera looks along, in world space: the family's `forward`.
    pub fn forward(&self) -> [f64; 3] {
        let (sy, cy) = self.yaw_rad.sin_cos();
        let (sp, cp) = self.pitch_rad.sin_cos();
        [sy * cp, sp, cy * cp]
    }

    /// The orthonormal basis `(right, up, forward)`, the family's own: `right = up × forward`.
    ///
    /// At yaw 0 this is `(+X, +Y, +Z)`, which is the family's screen right because its view matrix
    /// is a mirror. This renderer draws a proper view, so the movement uses [`screen_basis`].
    pub fn basis(&self) -> ([f64; 3], [f64; 3], [f64; 3]) {
        let pitch = self.pitch_rad.clamp(-MAX_PITCH_RAD, MAX_PITCH_RAD);
        let (sy, cy) = self.yaw_rad.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        let forward = [sy * cp, sp, cy * cp];
        let right = cross([0.0, 1.0, 0.0], forward);
        let right = normalise(right).unwrap_or([1.0, 0.0, 0.0]);
        let up = cross(forward, right);
        let up = normalise(up).unwrap_or([0.0, 1.0, 0.0]);
        (right, up, forward)
    }

    /// The look, once: the family's pointer mapping with this renderer's turn direction.
    ///
    /// The family turns `yaw += dx · rate` because `+X` is its screen right. This renderer's screen
    /// right is `-X`, so the yaw runs the other way — the same negation the basis carries, in the
    /// one place a turn happens. The pitch is taken away from the pointer and clamped, as in
    /// `shploingus/src/main.rs:2952`.
    pub fn look(&mut self, dx: f64, dy: f64) {
        self.yaw_rad -= dx * LOOK_RAD_PER_MOTION_UNIT;
        self.pitch_rad =
            (self.pitch_rad - dy * LOOK_RAD_PER_MOTION_UNIT).clamp(-MAX_PITCH_RAD, MAX_PITCH_RAD);
    }
}

/// The camera's two horizontal axes at a yaw, as **this renderer draws them**.
///
/// `forward` is the family's own. `right` is the family's `up × forward` negated, because this
/// page's view is a proper rotation where the family's is a mirror: the same axis, read the way the
/// screen shows it.
pub fn screen_basis(yaw_rad: f64) -> Basis {
    let (sy, cy) = yaw_rad.sin_cos();
    Basis {
        forward: [sy, cy],
        right: [-cy, sy],
    }
}

/// The one name the movement, the door in reach and the page's aim all use.
pub fn basis_for_yaw(yaw_rad: f64) -> Basis {
    screen_basis(yaw_rad)
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalise(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !len.is_finite() || len == 0.0 {
        return None;
    }
    Some([v[0] / len, v[1] / len, v[2] / len])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The family's own test, kept: yaw zero looks down positive Z.
    #[test]
    fn yaw_zero_looks_down_positive_z() {
        let cam = Camera::standard([0.0, 0.0, 0.0], 220.0);
        assert_eq!(cam.forward(), [0.0, 0.0, 1.0]);
    }

    /// The family's own test, kept: the basis is orthonormal and right-handed under its own
    /// convention.
    #[test]
    fn the_family_basis_is_orthonormal_and_right_handed() {
        let mut cam = Camera::standard([0.0, 0.0, 0.0], 220.0);
        for (yaw, pitch) in [(0.3, 0.2), (-1.1, -0.4), (2.7, 0.9)] {
            cam.yaw_rad = yaw;
            cam.pitch_rad = pitch;
            let (r, u, f) = cam.basis();
            let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            for v in [r, u, f] {
                assert!((dot(v, v) - 1.0).abs() < 1e-12, "not unit: {v:?}");
            }
            assert!(dot(r, u).abs() < 1e-12);
            assert!(dot(r, f).abs() < 1e-12);
            assert!(dot(u, f).abs() < 1e-12);
            let c = cross(r, u);
            for i in 0..3 {
                assert!((c[i] - f[i]).abs() < 1e-12, "not right-handed");
            }
        }
    }

    /// **The mirror, pinned.** The family's right at yaw 0 is `+X`; this renderer's screen right is
    /// `-X`; the forward is the same vector in both. A change to one that does not carry the other
    /// is the fault that put D and then W on the wrong side.
    #[test]
    fn the_family_right_and_the_screen_right_are_negatives_and_the_forward_is_shared() {
        let cam = Camera::standard([0.0, 0.0, 0.0], 220.0);
        let (right, _up, forward) = cam.basis();
        assert_eq!(right, [1.0, 0.0, 0.0], "the family's right at yaw 0");
        assert_eq!(forward, [0.0, 0.0, 1.0]);
        let screen = screen_basis(0.0);
        assert_eq!(screen.forward, [0.0, 1.0], "the same forward, in (x, z)");
        assert_eq!(screen.right, [-1.0, 0.0], "the screen right is the negation");
        // And at a yaw that is not zero, the same statement on both axes.
        for yaw in [0.7f64, -2.1, 3.0] {
            let mut c = Camera::standard([0.0, 0.0, 0.0], 220.0);
            c.yaw_rad = yaw;
            let (right, _up, forward) = c.basis();
            let screen = screen_basis(yaw);
            assert!((forward[0] - screen.forward[0]).abs() < 1e-12);
            assert!((forward[2] - screen.forward[1]).abs() < 1e-12);
            assert!((right[0] + screen.right[0]).abs() < 1e-12, "yaw {yaw}");
            assert!((right[2] + screen.right[1]).abs() < 1e-12, "yaw {yaw}");
            // The screen pair is square, so a sign slip in one of them is not a square pair.
            let square = screen.forward[0] * screen.right[0] + screen.forward[1] * screen.right[1];
            assert!(square.abs() < 1e-12, "the screen basis is not square at yaw {yaw}");
        }
    }

    /// The look is the family's rate and clamp, with this renderer's turn direction, and the yaw
    /// accumulates without a wrap.
    #[test]
    fn the_look_turns_at_the_family_rate_and_the_pitch_stops_short_of_the_pole() {
        let mut cam = Camera::standard([0.0, 0.0, 0.0], 220.0);
        cam.look(100.0, 0.0);
        assert!((cam.yaw_rad + 100.0 * LOOK_RAD_PER_MOTION_UNIT).abs() < 1e-12);
        // A pointer moved right turns the view toward what the screen shows on the right.
        let (right, _up, _f) = cam.basis();
        let screen = screen_basis(cam.yaw_rad);
        assert!(right[0] + screen.right[0] < 1e-12);
        for _ in 0..5000 {
            cam.look(0.0, 10.0);
        }
        assert!((cam.pitch_rad + MAX_PITCH_RAD).abs() < 1e-9, "pitch {}", cam.pitch_rad);
        for _ in 0..5000 {
            cam.look(0.0, -10.0);
        }
        assert!((cam.pitch_rad - MAX_PITCH_RAD).abs() < 1e-9);
        // No wrap: a long leftward drag is a large positive yaw, not a small one.
        let mut cam = Camera::standard([0.0, 0.0, 0.0], 220.0);
        for _ in 0..50 {
            cam.look(-100.0, 0.0);
        }
        assert!(cam.yaw_rad > 6.0, "the yaw wrapped to {}", cam.yaw_rad);
    }
}
