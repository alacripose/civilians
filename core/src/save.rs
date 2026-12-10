//! Save and load foundation.
//!
//! `civilians_game_contract.md:1321` lists "Save and load foundation" among the objectives
//! of **Phase 1 — First-person physical foundation**, and `:1335` asks that "Lighting
//! changes can be observed and persisted". This module is that foundation: it writes the
//! world's mutable state to a versioned little-endian blob and reads it back, so a session
//! survives the page being reloaded.
//!
//! # What is saved, and what is not
//!
//! The blob carries the body's whole physical state (feet, velocity, the grounded flag),
//! the look angles, the crouch key, and every door's position and target. That is the set
//! of things the world lets anything change today.
//!
//! **It does not carry a lamp state, because the world has none.** Lamps are brushes with
//! `KIND_LAMP` and no switch, so there is nothing to persist; claiming lighting
//! persistence would be claiming a capability the tree does not have. When the world gains
//! a lamp state this blob gains a section, and the magic says which layout it is.
//!
//! # Why a blob and not JSON
//!
//! It crosses the wasm ABI, so it is bytes: a fixed magic, a fixed order, and a length the
//! caller already knows. A truncated or foreign blob is refused and **changes nothing** —
//! the load reads into locals and only writes the world once the whole blob has been read,
//! so a half-read save can never leave a body in a pose it was never in.

use crate::world::World;

/// The magic carries the version, so a reader can refuse a blob it does not know.
/// `CIV2` adds the lamp states: a lighting change is part of the save, because
/// `civilians_game_contract.md:1335` asks that it be persisted.
/// `CIV5` adds the story: what was found and in what order. A `CIV4` blob is refused by the magic
/// and changes nothing, so a save from before the story existed is never half-read. `:1436`.
pub const MAGIC: &[u8; 4] = b"CIV6";

fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn take_u32(bytes: &[u8], at: &mut usize) -> Option<u32> {
    let end = at.checked_add(4)?;
    let slice = bytes.get(*at..end)?;
    *at = end;
    let mut word = [0u8; 4];
    word.copy_from_slice(slice);
    Some(u32::from_le_bytes(word))
}

fn put_f32(out: &mut Vec<u8>, v: f32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn take_f32(bytes: &[u8], at: &mut usize) -> Option<f32> {
    let end = at.checked_add(4)?;
    let slice = bytes.get(*at..end)?;
    *at = end;
    let mut word = [0u8; 4];
    word.copy_from_slice(slice);
    Some(f32::from_le_bytes(word))
}

fn take_triple(bytes: &[u8], at: &mut usize) -> Option<[f64; 3]> {
    let x = take_f32(bytes, at)? as f64;
    let y = take_f32(bytes, at)? as f64;
    let z = take_f32(bytes, at)? as f64;
    Some([x, y, z])
}

/// Write the world's mutable state.
pub fn save(w: &World) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + 8 * 4 + 2 + 4 + 8 * w.doors.len());
    out.extend_from_slice(MAGIC);
    for v in w.body.motion.feet {
        put_f32(&mut out, v as f32);
    }
    for v in w.body.motion.velocity {
        put_f32(&mut out, v as f32);
    }
    put_f32(&mut out, w.yaw());
    put_f32(&mut out, w.pitch());
    out.push(u8::from(w.crouched));
    out.push(u8::from(w.body.motion.grounded));
    out.extend_from_slice(&(w.doors.len() as u32).to_le_bytes());
    for door in &w.doors {
        put_f32(&mut out, door.open);
        put_f32(&mut out, door.target);
    }
    out.extend_from_slice(&(w.lamps.len() as u32).to_le_bytes());
    for lamp in &w.lamps {
        out.push(u8::from(lamp.on));
    }
    // `CIV3` adds world time and the machines: `civilians_game_contract.md:1380` asks machine
    // behaviour to persist across revisits and save/load, so a machine is part of the save and
    // not a decoration the page rebuilds.
    put_f32(&mut out, w.time as f32);
    put_u32(&mut out, w.machines.list.len() as u32);
    for machine in &w.machines.list {
        for v in machine.feet {
            put_f32(&mut out, v as f32);
        }
        put_u32(&mut out, machine.heading_for as u32);
        put_f32(&mut out, machine.wait as f32);
        put_u32(&mut out, machine.visited);
        put_f32(&mut out, machine.travel as f32);
        put_u32(&mut out, machine.met.len() as u32);
        for place in &machine.met {
            for v in place {
                put_f32(&mut out, *v as f32);
            }
        }
        put_u32(&mut out, machine.disagreements);
        put_u32(&mut out, machine.personal.map(|p| p.kept).unwrap_or(0));
        put_u32(&mut out, machine.ritual.map(|r| r.kept).unwrap_or(0));
        // `CIV6` adds what each machine knows of the others: the relationships a session made are
        // part of the save, so they still change the working day after a reload. `:1375`, `:1470`.
        put_u32(&mut out, machine.knows.len() as u32);
        for (id, affinity) in &machine.knows {
            put_u32(&mut out, *id);
            put_u32(&mut out, *affinity as u32);
        }
    }
    // `CIV4` adds the discovery: the card is out of the tin, so the room reads differently and the
    // porter keeps the board stop on the next load. `:1399`, `:1401`.
    out.push(u8::from(w.found_card));
    // `CIV5` adds the story: the discoveries and the order they were found in, so a reload keeps
    // both the finds and what they mean together. `:1436`, `:1437`.
    out.push(w.story.order.len().min(255) as u8);
    for id in &w.story.order {
        let index = crate::story::DISCOVERIES
            .iter()
            .position(|d| d.id == *id)
            .unwrap_or(255);
        out.push(index as u8);
    }
    out
}

/// Read a blob back into the world.
///
/// Returns `false` and leaves the world untouched for a blob it does not know, a blob that
/// ends early, or a blob whose door count does not match the world it is loaded into: a save
/// from another facility is not this facility's save.
pub fn load(w: &mut World, bytes: &[u8]) -> bool {
    if bytes.len() < MAGIC.len() || &bytes[0..MAGIC.len()] != MAGIC {
        return false;
    }
    let mut at = MAGIC.len();
    let Some(feet) = take_triple(bytes, &mut at) else {
        return false;
    };
    let Some(velocity) = take_triple(bytes, &mut at) else {
        return false;
    };
    let (Some(yaw), Some(pitch)) = (take_f32(bytes, &mut at), take_f32(bytes, &mut at)) else {
        return false;
    };
    // The order here is the order the writer uses: the two pose bytes, then the door count.
    // Reading them the other way round made a blob this module wrote refuse to load.
    let Some(flags) = bytes.get(at..at + 2) else {
        return false;
    };
    at += 2;
    let Some(count) = bytes.get(at..at + 4) else {
        return false;
    };
    let mut counted = [0u8; 4];
    counted.copy_from_slice(count);
    at += 4;
    if u32::from_le_bytes(counted) as usize != w.doors.len() {
        return false;
    }
    let mut doors = Vec::with_capacity(w.doors.len());
    for _ in 0..w.doors.len() {
        let (Some(open), Some(target)) = (take_f32(bytes, &mut at), take_f32(bytes, &mut at)) else {
            return false;
        };
        doors.push((open, target));
    }
    let Some(lamp_count) = bytes.get(at..at + 4) else {
        return false;
    };
    let mut counted_lamps = [0u8; 4];
    counted_lamps.copy_from_slice(lamp_count);
    at += 4;
    if u32::from_le_bytes(counted_lamps) as usize != w.lamps.len() {
        return false;
    }
    let Some(lamp_states) = bytes.get(at..at + w.lamps.len()) else {
        return false;
    };
    at += w.lamps.len();
    let Some(time) = take_f32(bytes, &mut at) else {
        return false;
    };
    let Some(machine_count) = take_u32(bytes, &mut at) else {
        return false;
    };
    if machine_count as usize != w.machines.list.len() {
        return false;
    }
    type MachineState = (
        [f64; 3],
        usize,
        f64,
        u32,
        f64,
        Vec<[f64; 3]>,
        u32,
        u32,
        u32,
        Vec<(u32, i32)>,
    );
    let mut machine_states: Vec<MachineState> = Vec::with_capacity(machine_count as usize);
    for _ in 0..machine_count {
        let Some(feet) = take_triple(bytes, &mut at) else {
            return false;
        };
        let (Some(heading_for), Some(wait), Some(visited), Some(travel)) = (
            take_u32(bytes, &mut at),
            take_f32(bytes, &mut at),
            take_u32(bytes, &mut at),
            take_f32(bytes, &mut at),
        ) else {
            return false;
        };
        let Some(met_count) = take_u32(bytes, &mut at) else {
            return false;
        };
        let mut met = Vec::with_capacity(met_count as usize);
        for _ in 0..met_count {
            let Some(place) = take_triple(bytes, &mut at) else {
                return false;
            };
            met.push(place);
        }
        let (Some(disagreements), Some(personal_kept), Some(ritual_kept)) = (
            take_u32(bytes, &mut at),
            take_u32(bytes, &mut at),
            take_u32(bytes, &mut at),
        ) else {
            return false;
        };
        let Some(knows_count) = take_u32(bytes, &mut at) else {
            return false;
        };
        let mut knows: Vec<(u32, i32)> = Vec::with_capacity(knows_count as usize);
        for _ in 0..knows_count {
            let (Some(id), Some(affinity)) = (take_u32(bytes, &mut at), take_u32(bytes, &mut at))
            else {
                return false;
            };
            knows.push((id, affinity as i32));
        }
        machine_states.push((
            feet,
            heading_for as usize,
            wait as f64,
            visited,
            travel as f64,
            met,
            disagreements,
            personal_kept,
            ritual_kept,
            knows,
        ));
    }
    let Some(found_card) = bytes.get(at) else {
        return false;
    };
    at += 1;
    // The story: a count and one index per discovery. An index the register does not have is a
    // blob this world cannot read, and it is refused rather than dropped.
    let Some(count) = bytes.get(at).copied() else {
        return false;
    };
    at += 1;
    let mut found: Vec<&'static str> = Vec::new();
    for _ in 0..count {
        let Some(index) = bytes.get(at).copied() else {
            return false;
        };
        at += 1;
        let Some(d) = crate::story::DISCOVERIES.get(index as usize) else {
            return false;
        };
        found.push(d.id);
    }
    if at != bytes.len() {
        return false;
    }

    w.body.motion.feet = feet;
    w.body.motion.velocity = velocity;
    w.body.motion.grounded = flags[1] != 0;
    w.crouched = flags[0] != 0;
    w.set_yaw(yaw);
    w.camera.pitch_rad = pitch as f64;
    for (door, (open, target)) in w.doors.iter_mut().zip(doors) {
        door.open = open;
        door.target = target;
    }
    for (lamp, state) in w.lamps.iter_mut().zip(lamp_states) {
        lamp.on = *state != 0;
    }
    w.time = time as f64;
    for (machine, state) in w.machines.list.iter_mut().zip(machine_states) {
        machine.feet = state.0;
        machine.heading_for = state.1.min(machine.stops.len().saturating_sub(1));
        machine.wait = state.2;
        machine.visited = state.3;
        machine.travel = state.4;
        machine.met = state.5;
        machine.disagreements = state.6;
        if let Some(entry) = machine.personal.as_mut() {
            entry.kept = state.7;
        }
        if let Some(entry) = machine.ritual.as_mut() {
            entry.kept = state.8;
        }
        machine.knows = state.9;
    }
    w.story.order = found;
    w.found_card = *found_card != 0;
    // The card is put back in the rack and the porter keeps its board stop, so a load restores the
    // reading the room had and not only the flag.
    w.after_discovery();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::test_facility;

    fn world() -> World {
        let mut w = test_facility();
        w.brush_pack();
        w
    }

    #[test]
    fn the_round_trip_restores_the_pose_and_the_doors() {
        let mut w = world();
        w.teleport(20.1, 0.0, -12.8, 0.5);
        w.body.motion.feet = [20.1, 1.25, -12.8];
        w.body.motion.velocity = [0.5, -0.25, 0.125];
        w.body.motion.grounded = true;
        w.crouched = true;
        w.set_yaw(1.5);
        w.camera.pitch_rad = -0.25;
        w.doors[0].open = 0.75;
        w.doors[0].target = 1.0;

        let blob = save(&w);
        let (feet_before, yaw_before, open_before) = (w.body.motion.feet, w.yaw(), w.doors[0].open);

        // A different state, then the blob is read back over it.
        w.teleport(0.0, 0.0, 9.5, 0.0);
        w.body.motion.velocity = [0.0; 3];
        w.body.motion.grounded = false;
        w.crouched = false;
        w.set_yaw(0.0);
        w.camera.pitch_rad = 0.0;
        w.doors[0].open = 0.0;
        w.doors[0].target = 0.0;

        assert!(load(&mut w, &blob), "a blob this module wrote must load");
        // The blob is f32 because it crosses the wasm ABI as f32, so the round trip is to
        // f32 precision. Comparing with == compared the f64 the world holds against the f32
        // the blob can carry, and refused a save that was correct.
        let close = |a: f64, b: f64| (a - b).abs() < 1e-5;
        assert!(
            feet_before.iter().zip(w.body.motion.feet).all(|(b, a)| close(*b, a)),
            "feet {feet_before:?} vs {:?}",
            w.body.motion.feet
        );
        assert!((w.yaw() - yaw_before).abs() < 1e-6, "yaw");
        assert!((w.doors[0].open - open_before).abs() < 1e-6, "door open");
        assert!(w.body.motion.grounded, "grounded");
        assert!(w.crouched, "crouched");
        assert!((w.body.motion.velocity[2] - 0.125).abs() < 1e-6, "velocity z");
        assert!((w.doors[0].target - 1.0).abs() < 1e-6, "door target");
    }

    #[test]
    fn a_blob_that_ends_early_is_refused_and_changes_nothing() {
        let mut w = world();
        w.teleport(20.1, 0.0, -12.8, 0.0);
        let blob = save(&w);
        let feet = w.body.motion.feet;
        for cut in [0, 3, 12, blob.len() - 1] {
            assert!(!load(&mut w, &blob[..cut]), "a blob cut to {cut} bytes must be refused");
            assert_eq!(w.body.motion.feet, feet, "a refused load must not move the body");
        }
        assert!(!load(&mut w, b"NOPE"), "a foreign magic must be refused");
    }

    #[test]
    fn a_save_from_another_facility_is_refused() {
        let mut mine = world();
        let mut other = world();
        other.doors.pop();
        let blob = save(&other);
        let feet = mine.body.motion.feet;
        assert!(!load(&mut mine, &blob), "a door count that does not match must be refused");
        assert_eq!(mine.body.motion.feet, feet);
    }

    /// `civilians_game_contract.md:1335`: a lamp has a state, the civilian changes it in the
    /// world, and the change survives a reload.
    #[test]
    fn a_lamp_switch_turns_the_light_off_and_a_reload_keeps_it_off() {
        let mut w = world();
        // The lamp the fixture adds last is the one over the intake hall.
        let idx = w.lamps.len() - 1;
        let b = w.brushes[w.lamps[idx].brush];
        let x = (b.min[0] + b.max[0]) * 0.5;
        let z = (b.min[2] + b.max[2]) * 0.5;
        // Stand under the switch: the eye is inside the reach of the lamp above it.
        w.teleport(x, 0.0, z, 0.0);
        w.step(0.016, 0.0, 0.0, false, false);
        assert!(w.near_lamp >= 0, "the lamp above the body is in reach");
        assert!(w.lamps[idx].on, "a lamp starts lit");
        assert_eq!(w.interact(), 1000 + idx as i32, "the switch answers");
        assert!(!w.lamps[idx].on, "the switch turned the lamp off");
        let blob = save(&w);
        assert!(load(&mut w, &blob), "the blob this module wrote must load");
        assert!(!w.lamps[idx].on, "the reload keeps the lamp off");
        assert_eq!(w.interact(), 1000 + idx as i32, "the same lamp answers after the load");
        assert!(w.lamps[idx].on, "the switch turns it back on");
    }
}
