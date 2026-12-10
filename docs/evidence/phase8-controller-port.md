# The player controller is the family's, and two things that were wired are now seen

Commits: `fde955f` (the camera and the port), `96cba21` (the wall shadow and the foundry mix).
Deployed page: `https://alacripose.github.io/civilians/`, CI `pages` run 48628764692 on `96cba21`:
success.

## The rule that says whose controller this is

`F:\Documents\systems_orchestration_manager\AGENTS.md:32`:

> Rule of Three: the third instance of a pattern should trigger refactoring and deduplication. The
> 1st and 2nd absolutely should not.

`:34`:

> don't prematurely abstract. don't write code if someone else already did it for us.

A second player controller is the second instance of a pattern the family already has, and it is the
instance that broke twice. The family's file is now the file this game walks on.

## The family's controller, quoted

Family root `C:\Users\ala\Documents\shploingus-clean`. Civilians' `core/src/motion.rs` was already a
hand port of `crates/voxel-client/src/motion.rs` (same `Wish`, `Player`, `step`, `accelerate`,
`air_accelerate`, `move_body`, same constants, with `Collision` in place of `Solidity` and the
contract's own `height_for` and ladder branch). What was **not** the family's was the camera: the
basis lived in `motion::camera_basis` and the look lived in `World` as two loose `f32`s.

* **Input** — `crates/shploingus/src/main.rs:5627-5652`, `walk_player`:
  `forward: key(KeyCode::KeyW) - key(KeyCode::KeyS)`,
  `strafe: key(KeyCode::KeyD) - key(KeyCode::KeyA)`, Ctrl sneak, Shift sprint, Space jump, and the
  call `self.player.advance(&wish, self.camera.yaw_rad, dt, &world)` (`:5650`). Civilians' page
  builds the same four numbers (`src/main.ts`, `civ_tick(dt, fwd, strafe, jump, crouch)`).
* **Walk and acceleration** — `motion.rs:552-571` `wish_direction` (diagonal scaled up to the unit
  circle: `if length < 1.0 { 1.0 }`), `:686` `accelerate`, `:711` `air_accelerate`, `:743`
  `move_body`, `:490` `step` ("the wish direction first, the jump, then water, then ground-or-air,
  then the move — and gravity last"), `:470` `advance` (banked `MAX_DT`, whole `PLAYER_STEP` ticks).
* **Camera and look** — `crates/voxel-client/src/camera.rs`: `MAX_PITCH_RAD` `:70` (1.569 051 2),
  `standard` `:127` (yaw 0 down `+Z`, 70°), `forward` `:184`, `basis` `:194` (`right = world_up ×
  forward`, `up = forward × right`, pitch clamped at the read). The look is
  `crates/shploingus/src/main.rs:2951-2954`: `yaw += dx · LOOK_RAD_PER_MOTION_UNIT`, pitch taken away
  and clamped, with the rate at `:321` (`0.0022`).
* **Step and collision** — `motion.rs:743-830` `move_body`: one body radius, the axis-separated
  sweep the reference uses, `Collision`/`Solidity` as the seam.
* **Ladder and door reach** — the family has neither; Civilians' contract adds them, and they are
  the two seams this port keeps: `core/src/motion.rs::climb` (the ladder branch, one wish forward
  with gravity off) and `core/src/world.rs::find_near_door`, which now asks the same basis as the
  movement.

## The port

`core/src/camera.rs` is new: the family's `Camera` (`position_m`, `yaw_rad`, `pitch_rad`,
`roll_rad`, `fov_y_rad`, `near_m`, `far_m`), `MAX_PITCH_RAD`, `LOOK_RAD_PER_MOTION_UNIT`,
`forward()`, `basis()` and `look()`, with the family's line numbers in its header. `World` stores
one `Camera`; `World::look` calls `Camera::look`; `civ_player_yaw`, `civ_player_pitch`,
`civ_camera_basis`, the save's yaw/pitch and `find_near_door` all read it. **Deleted:** the old
`motion::CameraBasis`, `motion::camera_basis`, the two loose `World` fields and the two duplicated
constants. There is no second copy of forward, right or the look in the repository.

### The one difference, measured

`Camera::basis` is kept verbatim, mirror included. `camera.rs:199-206` (family) explains the triple
it builds; `view_projection` builds the view from `[right, up, -forward]`, determinant `-1`: the
family's view is a mirror, so `+X` is its screen right. Three's view is a proper rotation, so at yaw
0 the screen right here is `-X`. So `Camera::basis()` returns the family's reading, `screen_basis()`
returns the same axes read as this renderer draws them (`forward = (sin, cos)`, `right = (-cos,
sin)`), and `basis_for_yaw` is that one function. The look turns the other way for the same reason.
`the_family_right_and_the_screen_right_are_negatives_and_the_forward_is_shared` pins both together,
so neither can be changed alone.

## The four-key proof, on the old code and on the new

`core/tests/probe.rs::the_four_keys_follow_the_camera_basis`, unchanged assertions: W and S follow
the camera's forward, D and A its right, at yaws 0, 1.2, −2.2, 3.0.

Before the port (`docs/evidence/phase8-four-keys-before-port.txt`, on `7db5ee5`):

    yaw +0.00 W: moved (+0.000, +1.942) m, dot with the camera axis +1.0000
    yaw +0.00 S: moved (+0.000, -1.942) m, dot with the camera axis -1.0000
    yaw +0.00 D: moved (-1.942, +0.000) m, dot with the camera axis +1.0000
    yaw +0.00 A: moved (+1.942, +0.000) m, dot with the camera axis -1.0000
    ...
    test result: ok. 1 passed; 0 failed

After the port (`-after-port.txt`, on `fde955f`): the same sixteen lines, digit for digit, all
`±1.0000`, `1 passed`. The port changed whose basis it is, not where the keys go — which is what the
proof on both sides says.

Suite on `fde955f`, one real run: `cargo test --release` → 10 passed (lib, four of them new camera
tests) + 3 + 75 = **88 passed, 0 failed**; `npx tsc --noEmit` clean; `npm run build` clean.

## The walk, on the deployed page

`docs/evidence/phase8-walk-keys-deployed.json`, real key holds on `96cba21`:

| leg | key | from | to | metres | dot with camera forward |
| --- | --- | --- | --- | --- | --- |
| intake hall | W only | (0.00, 9.50) yaw 3.139 | (0.04, 4.49) yaw 3.139 | 5.01 | **+1** |
| corridor | W only | (0.04, 4.49) yaw 3.139 | (0.07, -3.81) yaw 3.139 | 8.30 | **+1** |
| back to the hall | S only | (0.07, -3.81) yaw 3.139 | (0.04, 7.63) yaw 3.139 | 11.44 | **-1** |

## The two that were wired and unseen

### The wall shadow, in shot

`tools/probe-shadow.mjs` reports the first frame the shadow exists and the point it stands on: body
(−3.17, 9.82) walking at the west wall, patch at (−6.24, 1.05, 10.96), 2.95 m ahead. That point is
**inside the service stub**: the chest ray passes through the hatch opening, so the old pose could
never show it. The still is framed from the geometry instead: the civilian stands two metres from
the intake hall's south wall, the thing that comes looking walks at him, and the shadow it throws
past him lands on the wall at (3.91, 1.05, 4.34) with the body behind the camera.

* Before: `docs/evidence/n-47-entity-shadow-on-the-wall.png` and `d-47-...` (the wall, no shadow).
* After: `docs/evidence/d-48-entity-shadow-on-the-wall.png`, and on the deployed page
  `docs/evidence/deployed-48-entity-shadow-on-the-wall.png` — same pose, reported by the page as
  `entity=1.93,6.47,1.95 shadow=1.00,3.91,1.05,4.34,2.94`.
* The map is now a drawn figure (head, shoulders, arms past the knees, two legs with a gap) and the
  opacity has a floor, `0.5 + 0.4 · (1 - d/3.4)`: the first version was a round glow at 0.13
  opacity, which is a smudge and not a person.

### The page's audio, in the foundry

The mix is now read where the civilian stands (`CIV_AUDIO_PATH`) and at the master
(`AnalyserNode`, RMS of the samples that reach the output — a gain is a wire, not a sound).

Local (`?shot=foundry-walk&run=20`, `docs/evidence/phase8-audio-foundry.json`): started true,
running true, **RMS 0.04944**, `ambient_foundry 0.3372`, `ambient_pit 0`, entity 0.0113, lamp hum
0.0297, 16 files decoded.

Deployed (`docs/evidence/phase8-audio-foundry-deployed.json`): started true, running true,
**RMS 0.0472**, `ambient_foundry 0.3375`, `ambient_pit 0`, 16 files. Not heard — this machine has no
output device a headless run can listen to, and nothing below claims it was.

## Playthrough, and the performance number

`docs/evidence/phase8-play-controls-deployed.log` on the deployed page: exit **0**, four
discoveries taken with real `KeyE` presses (the card in the tin, the ruin tally, the fitter's tin,
the sweeper's tin), `central true` after each, `end: found 4, central true, save 596 bytes`, and a
reload that keeps 4. The walk between them is the body's: 21 planned cells to the sweeper's tin, no
teleport.

`docs/evidence/phase8-perf-deployed.json` on `96cba21`: 240 frames, 210 steady, mean **4.162 ms**,
p95 4.2 ms, max 4.3 ms, 240.27 fps at 1280×720, ANGLE / RTX 2070 SUPER, D3D11.

## Phase 7, lines 1455-1470, line by line

`contracts/civilians_game_contract.md`:

    1455: - Complete visual production.
    1456: - Complete sound production.
    1457: - Refine movement and interactions.
    1458: - Balance threat behavior.
    1459: - Validate performance.
    1460: - Validate persistence.
    1461: - Conduct full playthroughs.
    1462:
    1463: Acceptance:
    1464:
    1465: - The game meets its established performance targets on the declared target hardware.
    1466: - No major behavior depends on an unverified scripted shortcut.
    1467: - The full world can be explored without broken collision or navigation.
    1468: - Machine relationships persist and produce observable consequences.
    1469: - No jumpscare-dependent sequence is required for the horror experience to function.
    1470: - A complete playthrough demonstrates the intended narrative and gameplay identity.

* **1455 — not produced.** Every district, machine and surface exists and has stills, but this pass
  added one surface (the shadow map) and no others: the ruin and the pit are still the thinnest
  material, and no still has been taken of the whole route in one continuous take.
* **1456 — partly produced.** Sixteen authored files, per-surface steps, per-lamp hum, machine
  signature and idle, three district beds, the entity's presence, all measured in place. Not done:
  no music, no voice, no panning by direction (a source is a distance and a wall loss, not a
  bearing).
* **1457 — produced for the player path.** The port above, and the four-key proof on both sides of
  it. Interactions (doors, lamps, hiding, the four discoveries) were re-run to the end on the
  deployed page. Not done: no separate pass on the ladder against the family's step, which has no
  ladder.
* **1458 — not produced.** The entity walks its errand, sees, comes and hears; no balance numbers
  exist for sight range, arrival time or how often a civilian is caught.
* **1459 — produced.** 240.27 fps mean, 4.162 ms, on the declared hardware, from the page.
* **1460 — produced.** Save 596 bytes, reload keeps four discoveries and `central true`; lamps and
  doors persist across reload (`09`/`11` stills).
* **1461 — produced.** One full playthrough, exit 0, four discoveries, above.
* **1465 — met on this machine, not "declared".** 240 fps at 1280×720 on an RTX 2070 SUPER; the
  contract does not name a target machine, so the number stands for this one.
* **1466 — met.** The playthrough uses real key holds and real `KeyE`; `place`, `go`, `cam` and
  `run` exist for stills only and are named as such in the page and in the still's evidence line.
* **1467 — met for the walk that was played.** The four discoveries are reached through the
  collision world (21 planned cells for one leg), and the corridor, the duct and the pit were
  walked. Not proven: every brush in the ruin.
* **1468 — partly.** The machines work their routes and the porter goes to look when the card is
  out (`31`), and the helpers sweep a place into `hiding` while nobody is there. Not proven: a
  chain where one machine's state changes another's route and a still shows both.
* **1469 — met.** There is no jumpscare sequence at all; the horror is the body, the sound and the
  light.
* **1470 — met as far as a played run can show it.** Four discoveries in contract order, `central
  true` throughout, and the body still coming after the last one.

## What is still not done

1. The ladder branch is Civilians' own and has not been compared step by step with the family's
   `move_body`; the family has no ladder.
2. Audio has no bearing, only distance and wall loss.
3. No threat balance pass, and no still that shows two machines' states causing each other.
4. The ruin's collision is unproven beyond the tally route.
