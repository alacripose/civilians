//! The authoritative world.
//!
//! Representation chosen by the Phase 0 prototype: **solid box brushes**,
//! authored in Rust, used for two jobs at once — collision for the civilian and
//! occlusion for sound. There is no separate navmesh, no navigation graph and no
//! render-side truth: the renderer draws the brush list this file owns
//! (`brush_pack`).
//!
//! Doors, ladders and lamps are brushes with a kind. A door's collider shrinks
//! along its long axis as it slides open, which is also how the renderer moves
//! its mesh, so state and picture cannot disagree.

pub const KIND_SOLID: u8 = 0;
pub const KIND_DOOR: u8 = 1;
pub const KIND_LADDER: u8 = 2;
pub const KIND_LAMP: u8 = 3;

pub const MAT_CONCRETE: u8 = 0;
pub const MAT_STEEL: u8 = 1;
pub const MAT_GRATE: u8 = 2;
pub const MAT_DOOR: u8 = 3;
pub const MAT_LAMP: u8 = 4;

pub const PLAYER_RADIUS: f32 = 0.28;
pub const STAND_HEIGHT: f32 = 1.78;
pub const CROUCH_HEIGHT: f32 = 1.05;
pub const STAND_EYE: f32 = 1.66;
pub const CROUCH_EYE: f32 = 0.92;
pub const STEP_HEIGHT: f32 = 0.36;
pub const GRAVITY: f32 = -18.0;
pub const WALK_SPEED: f32 = 2.7;
pub const CROUCH_SPEED: f32 = 1.35;
pub const CLIMB_SPEED: f32 = 1.75;
pub const JUMP_SPEED: f32 = 5.1;
pub const DOOR_SPEED: f32 = 1.7;
pub const REACH: f32 = 1.9;

#[derive(Clone, Copy, Debug)]
pub struct Brush {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub kind: u8,
    pub id: u32,
    pub mat: u8,
}

impl Brush {
    pub fn new(min: [f32; 3], max: [f32; 3], kind: u8, id: u32, mat: u8) -> Self {
        Self { min, max, kind, id, mat }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Player {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub grounded: bool,
    pub crouched: bool,
    pub climbing: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Door {
    pub id: u32,
    pub brush: usize,
    pub open: f32,
    pub target: f32,
}

#[derive(Clone, Debug, Default)]
pub struct World {
    pub brushes: Vec<Brush>,
    pub doors: Vec<Door>,
    pub player: Player,
    pub near_door: i32,
    pub pack: Vec<f32>,
}

fn circle_overlap_xz(mn: &[f32; 3], mx: &[f32; 3], x: f32, z: f32) -> bool {
    let cx = x.clamp(mn[0], mx[0]);
    let cz = z.clamp(mn[2], mx[2]);
    let dx = x - cx;
    let dz = z - cz;
    dx * dx + dz * dz < PLAYER_RADIUS * PLAYER_RADIUS
}

fn box_overlap(alo: [f32; 3], ahi: [f32; 3], blo: [f32; 3], bhi: [f32; 3]) -> bool {
    alo[0] < bhi[0]
        && ahi[0] > blo[0]
        && alo[1] < bhi[1]
        && ahi[1] > blo[1]
        && alo[2] < bhi[2]
        && ahi[2] > blo[2]
}

/// Where a circle of `PLAYER_RADIUS` must sit on `axis` after crossing `sign`.
fn resolve_axis(
    mn: &[f32; 3],
    mx: &[f32; 3],
    px: f32,
    pz: f32,
    axis: usize,
    sign: f32,
) -> Option<f32> {
    let r = PLAYER_RADIUS;
    if axis == 0 {
        let db = if pz < mn[2] {
            mn[2] - pz
        } else if pz > mx[2] {
            pz - mx[2]
        } else {
            0.0
        };
        if db >= r {
            return None;
        }
        let half = (r * r - db * db).sqrt();
        let lo = mn[0] - half;
        let hi = mx[0] + half;
        if px <= lo || px >= hi {
            return None;
        }
        Some(if sign > 0.0 { lo } else { hi })
    } else {
        let db = if px < mn[0] {
            mn[0] - px
        } else if px > mx[0] {
            px - mx[0]
        } else {
            0.0
        };
        if db >= r {
            return None;
        }
        let half = (r * r - db * db).sqrt();
        let lo = mn[2] - half;
        let hi = mx[2] + half;
        if pz <= lo || pz >= hi {
            return None;
        }
        Some(if sign > 0.0 { lo } else { hi })
    }
}

/// Segment against a box, slab method, endpoints excluded.
fn segment_hits_box(a: [f32; 3], b: [f32; 3], mn: [f32; 3], mx: [f32; 3]) -> bool {
    let mut tmin: f32 = 0.0;
    let mut tmax: f32 = 1.0;
    for k in 0..3 {
        let d = b[k] - a[k];
        if d.abs() < 1e-6 {
            if a[k] < mn[k] || a[k] > mx[k] {
                return false;
            }
            continue;
        }
        let mut t1 = (mn[k] - a[k]) / d;
        let mut t2 = (mx[k] - a[k]) / d;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
        }
        tmin = tmin.max(t1);
        tmax = tmax.min(t2);
        if tmin > tmax {
            return false;
        }
    }
    tmax > 0.001 && tmin < 0.999
}

impl World {
    pub fn collider(&self, i: usize) -> Option<([f32; 3], [f32; 3])> {
        let b = self.brushes.get(i)?;
        match b.kind {
            KIND_SOLID => Some((b.min, b.max)),
            KIND_DOOR => {
                let door = self.doors.iter().find(|d| d.brush == i)?;
                let closed = (1.0 - door.open).clamp(0.0, 1.0);
                if closed <= 0.02 {
                    return None;
                }
                let mn = b.min;
                let mut mx = b.max;
                let len_x = b.max[0] - b.min[0];
                let len_z = b.max[2] - b.min[2];
                if len_x >= len_z {
                    mx[0] = mn[0] + len_x * closed;
                } else {
                    mx[2] = mn[2] + len_z * closed;
                }
                Some((mn, mx))
            }
            _ => None,
        }
    }

    pub fn height(&self) -> f32 {
        if self.player.crouched {
            CROUCH_HEIGHT
        } else {
            STAND_HEIGHT
        }
    }

    pub fn eye_height(&self) -> f32 {
        if self.player.crouched {
            CROUCH_EYE
        } else {
            STAND_EYE
        }
    }

    pub fn eye(&self) -> [f32; 3] {
        [
            self.player.pos[0],
            self.player.pos[1] + self.eye_height(),
            self.player.pos[2],
        ]
    }

    fn clear_at(&self, pos: [f32; 3], height: f32) -> bool {
        let lo = [
            pos[0] - PLAYER_RADIUS,
            pos[1] + 0.06,
            pos[2] - PLAYER_RADIUS,
        ];
        let hi = [pos[0] + PLAYER_RADIUS, pos[1] + height, pos[2] + PLAYER_RADIUS];
        for i in 0..self.brushes.len() {
            if let Some((mn, mx)) = self.collider(i) {
                if box_overlap(lo, hi, mn, mx) {
                    return false;
                }
            }
        }
        true
    }

    fn can_stand(&self) -> bool {
        self.clear_at(self.player.pos, STAND_HEIGHT)
    }

    fn slide(&self, mut p: [f32; 3], dx: f32, dz: f32, height: f32) -> ([f32; 3], bool) {
        let mut blocked = false;
        if dx != 0.0 {
            p[0] += dx;
            for i in 0..self.brushes.len() {
                let Some((mn, mx)) = self.collider(i) else { continue };
                if !(mn[1] < p[1] + height && mx[1] > p[1] + 0.06) {
                    continue;
                }
                if let Some(nx) = resolve_axis(&mn, &mx, p[0], p[2], 0, dx.signum()) {
                    p[0] = nx;
                    blocked = true;
                }
            }
        }
        if dz != 0.0 {
            p[2] += dz;
            for i in 0..self.brushes.len() {
                let Some((mn, mx)) = self.collider(i) else { continue };
                if !(mn[1] < p[1] + height && mx[1] > p[1] + 0.06) {
                    continue;
                }
                if let Some(nz) = resolve_axis(&mn, &mx, p[0], p[2], 2, dz.signum()) {
                    p[2] = nz;
                    blocked = true;
                }
            }
        }
        (p, blocked)
    }

    fn move_horizontal(&mut self, dx: f32, dz: f32, height: f32) {
        if dx == 0.0 && dz == 0.0 {
            return;
        }
        let start = self.player.pos;
        // The body is a cylinder: at a riser it meets the riser and the next
        // one. Each blocked attempt may climb one step, so the attempt repeats
        // until a height is free or no step is within reach.
        let mut lift = 0.0f32;
        for _ in 0..4 {
            let mut base = start;
            base[1] += lift;
            let (p, blocked) = self.slide(base, dx, dz, height);
            if !blocked {
                self.player.pos = p;
                if lift > 0.0 {
                    self.player.grounded = true;
                }
                return;
            }
            let want = [start[0] + dx, start[2] + dz];
            let mut next = f32::INFINITY;
            for i in 0..self.brushes.len() {
                let Some((mn, mx)) = self.collider(i) else { continue };
                if !circle_overlap_xz(&mn, &mx, want[0], want[1]) {
                    continue;
                }
                if mx[1] > base[1] + 0.005
                    && mx[1] <= start[1] + STEP_HEIGHT + 0.001
                    && mx[1] < next
                {
                    next = mx[1];
                }
            }
            if !next.is_finite() {
                self.player.pos = p;
                return;
            }
            lift = next - start[1] + 0.002;
            let mut lifted = start;
            lifted[1] = start[1] + lift;
            if !self.clear_at(lifted, height) {
                self.player.pos = p;
                return;
            }
        }
        let (p, _) = self.slide(start, dx, dz, height);
        self.player.pos = p;
    }

    fn floor_top(&self, pos: [f32; 3], depth: f32) -> Option<f32> {
        let mut top = f32::NEG_INFINITY;
        for i in 0..self.brushes.len() {
            let Some((mn, mx)) = self.collider(i) else { continue };
            if !circle_overlap_xz(&mn, &mx, pos[0], pos[2]) {
                continue;
            }
            if mx[1] <= pos[1] + 0.05 && mx[1] >= pos[1] - depth && mx[1] > top {
                top = mx[1];
            }
        }
        if top.is_finite() {
            Some(top)
        } else {
            None
        }
    }

    fn move_vertical(&mut self, dy: f32, height: f32) {
        let old = self.player.pos[1];
        let want = old + dy;
        if dy < 0.0 {
            let mut top = f32::NEG_INFINITY;
            for i in 0..self.brushes.len() {
                let Some((mn, mx)) = self.collider(i) else { continue };
                if !circle_overlap_xz(&mn, &mx, self.player.pos[0], self.player.pos[2]) {
                    continue;
                }
                if mx[1] <= old + 0.05 && mx[1] >= want && mx[1] > top {
                    top = mx[1];
                }
            }
            if top.is_finite() {
                self.player.pos[1] = top;
                self.player.vel[1] = 0.0;
                self.player.grounded = true;
            } else {
                self.player.pos[1] = want;
                self.player.grounded = false;
            }
        } else if dy > 0.0 {
            let head = want + height;
            let mut limit = f32::INFINITY;
            for i in 0..self.brushes.len() {
                let Some((mn, mx)) = self.collider(i) else { continue };
                if !circle_overlap_xz(&mn, &mx, self.player.pos[0], self.player.pos[2]) {
                    continue;
                }
                if mn[1] > old + 0.2 && mn[1] < head {
                    limit = limit.min(mn[1]);
                }
            }
            if limit.is_finite() {
                self.player.pos[1] = limit - height;
                self.player.vel[1] = 0.0;
            } else {
                self.player.pos[1] = want;
            }
            self.player.grounded = false;
        }
    }

    fn ladder_at(&self, pos: [f32; 3]) -> Option<Brush> {
        for b in &self.brushes {
            if b.kind != KIND_LADDER {
                continue;
            }
            let inside = pos[0] > b.min[0] - 0.05
                && pos[0] < b.max[0] + 0.05
                && pos[2] > b.min[2] - 0.05
                && pos[2] < b.max[2] + 0.05;
            if inside && pos[1] >= b.min[1] - 0.1 && pos[1] <= b.max[1] + 0.01 {
                return Some(*b);
            }
        }
        None
    }

    pub fn step(&mut self, dt: f32, fwd: f32, strafe: f32, jump: bool, crouch: bool) {
        let dt = dt.clamp(0.0, 0.05);

        // Doors move before collision, so a door that is opening frees the gap.
        for d in &mut self.doors {
            let delta = (d.target - d.open).clamp(-DOOR_SPEED * dt, DOOR_SPEED * dt);
            d.open = (d.open + delta).clamp(0.0, 1.0);
        }

        if crouch {
            self.player.crouched = true;
        } else if self.player.crouched && self.can_stand() {
            self.player.crouched = false;
        }
        let height = self.height();

        let ladder = self.ladder_at(self.player.pos);
        self.player.climbing = ladder.is_some();

        let (sy, cy) = (self.player.yaw.sin(), self.player.yaw.cos());
        let mut wx = -sy * fwd + cy * strafe;
        let mut wz = -cy * fwd - sy * strafe;
        let len = (wx * wx + wz * wz).sqrt();
        if len > 1.0 {
            wx /= len;
            wz /= len;
        }

        // On a ladder, forward is height. The civilian cannot also walk while
        // climbing, but must be able to step off at the top or bottom.
        if let Some(lad) = ladder {
            if fwd > 0.05 && self.player.pos[1] < lad.max[1] - 0.02 {
                wx = 0.0;
                wz = 0.0;
            }
        }
        let speed = if self.player.crouched { CROUCH_SPEED } else { WALK_SPEED };
        let accel = if self.player.grounded { 16.0 } else { 5.0 };
        let k = 1.0 - (-accel * dt).exp();
        self.player.vel[0] += (wx * speed - self.player.vel[0]) * k;
        self.player.vel[2] += (wz * speed - self.player.vel[2]) * k;

        if let Some(lad) = ladder {
            self.player.grounded = false;
            self.player.vel[1] = 0.0;
            let mut feet = self.player.pos[1] + fwd * CLIMB_SPEED * dt;
            feet = feet.clamp(lad.min[1], lad.max[1]);
            self.player.pos[1] = feet;
        } else {
            self.player.vel[1] += GRAVITY * dt;
            if jump && self.player.grounded {
                self.player.vel[1] = JUMP_SPEED;
                self.player.grounded = false;
            }
            self.move_vertical(self.player.vel[1] * dt, height);
        }

        self.move_horizontal(self.player.vel[0] * dt, self.player.vel[2] * dt, height);

        // Walking down a step: keep contact with the floor within one step.
        if self.player.grounded && !self.player.climbing && self.player.vel[1] <= 0.01 {
            if let Some(top) = self.floor_top(self.player.pos, STEP_HEIGHT) {
                self.player.pos[1] = top;
            }
        }

        self.near_door = self.find_near_door();
    }

    fn find_near_door(&self) -> i32 {
        let eye = self.eye();
        let (sy, cy) = (self.player.yaw.sin(), self.player.yaw.cos());
        let (fx, fz) = (-sy, -cy);
        let mut best = -1;
        let mut best_d = REACH;
        for (i, d) in self.doors.iter().enumerate() {
            let b = self.brushes[d.brush];
            let cx = (b.min[0] + b.max[0]) * 0.5;
            let cyy = (b.min[1] + b.max[1]) * 0.5;
            let cz = (b.min[2] + b.max[2]) * 0.5;
            let dx = cx - eye[0];
            let dy = cyy - eye[1];
            let dz = cz - eye[2];
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            if dist > best_d {
                continue;
            }
            let flat = (dx * dx + dz * dz).sqrt().max(0.001);
            if (dx / flat) * fx + (dz / flat) * fz < 0.35 {
                continue;
            }
            best_d = dist;
            best = i as i32;
        }
        best
    }

    pub fn interact(&mut self) -> i32 {
        let i = self.near_door;
        if i < 0 {
            return -1;
        }
        let d = &mut self.doors[i as usize];
        d.target = if d.target > 0.5 { 0.0 } else { 1.0 };
        i
    }

    pub fn look(&mut self, dx: f32, dy: f32) {
        self.player.yaw -= dx * 0.0022;
        if self.player.yaw > std::f32::consts::PI {
            self.player.yaw -= std::f32::consts::TAU;
        }
        if self.player.yaw < -std::f32::consts::PI {
            self.player.yaw += std::f32::consts::TAU;
        }
        self.player.pitch = (self.player.pitch - dy * 0.0022).clamp(-1.45, 1.45);
    }

    pub fn teleport(&mut self, x: f32, y: f32, z: f32, yaw: f32) {
        self.player.pos = [x, y, z];
        self.player.vel = [0.0; 3];
        self.player.yaw = yaw;
        self.player.pitch = 0.0;
        self.player.grounded = false;
        self.player.climbing = false;
    }

    /// Packed brushes for the renderer: nine floats per brush.
    pub fn brush_pack(&mut self) {
        self.pack.clear();
        for b in &self.brushes {
            self.pack.extend_from_slice(&[
                b.min[0], b.min[1], b.min[2], b.max[0], b.max[1], b.max[2], b.kind as f32,
                b.id as f32, b.mat as f32,
            ]);
        }
    }

    pub fn solid_at(&self, x: f32, y: f32, z: f32) -> bool {
        for i in 0..self.brushes.len() {
            if let Some((mn, mx)) = self.collider(i) {
                if x > mn[0] && x < mx[0] && y > mn[1] && y < mx[1] && z > mn[2] && z < mx[2] {
                    return true;
                }
            }
        }
        false
    }

    pub fn sound_loss(&self, a: [f32; 3], b: [f32; 3]) -> f32 {
        let mut hits = 0u32;
        for i in 0..self.brushes.len() {
            if let Some((mn, mx)) = self.collider(i) {
                if segment_hits_box(a, b, mn, mx) {
                    hits += 1;
                }
            }
        }
        let d = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt();
        hits as f32 * 6.0 + d * 0.06
    }
}
