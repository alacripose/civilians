# Controls, atmosphere, light, the entity, and the sound

Measured on 2026-12-10 against the deployed page
<https://alacripose.github.io/civilians/> at commits `b8f8562`, `cd0cf8d`, `54c6b17`.
Contract lines: §5.2 `:324` per-space light, `:326` `:330` `:332` `:333` `:334` lamps and darkness,
`:355` the entity, `:1221`-`:1232` plant, `:1229` vapour, `:1243`-`:1245` audio, `:374` `:402`
`:419` the sound bed and the signatures, Phase 7 `:1464`.

## 1. The control fix — one basis

The cause was not a sign. The page's camera and the walk each built a forward from their own copy of
sine and cosine, and a third copy sat in `find_near_door`. The camera looked along
`(sin yaw, cos yaw)`; the movement seam negated the key, and the ladder negated it again.

The fix: `motion::camera_basis(yaw)` returns `forward = (sin yaw, cos yaw)` and
`right = (-cos yaw, sin yaw)`. `wish_direction` builds the walk from it, `find_near_door` reads it,
`climb` uses `wish.forward` for up, and the page's camera is aimed through the same function, exposed
as `civ_camera_basis`. The seam no longer negates anything.

### The test, run first against the old code

`core/tests/probe.rs::the_four_keys_follow_the_camera_basis` walks each key on its own through
`World::step` at yaws 0, 1.2, -2.2 and 3.0, and compares the displacement with `camera_basis`.

Failure before the fix (exit 101):

```
yaw +0.00 W: moved (+0.000, -1.942) m, dot with the camera axis -1.0000
yaw +0.00 S: moved (+0.000, +1.942) m, dot with the camera axis +1.0000
yaw +0.00 D: moved (-1.942, +0.000) m, dot with the camera axis +1.0000
yaw +0.00 A: moved (+1.942, +0.000) m, dot with the camera axis -1.0000
W at yaw 0.00: its dot with the camera's axis is -1.0000, not +1.00
S at yaw 0.00: its dot with the camera's axis is +1.0000, not -1.00
test result: FAILED. 0 passed; 1 failed
```

Pass after the fix:

```
yaw +0.00 W +1.0000  S -1.0000  D +1.0000  A -1.0000
yaw +1.20 W +1.0000  S -1.0000  D +1.0000  A -1.0000
yaw -2.20 W +1.0000  S -1.0000  D +1.0000  A -1.0000
yaw +3.00 W +1.0000  S -1.0000  D +1.0000  A -1.0000
test result: ok. 1 passed; 0 failed
```

The eight existing probes that walked by a yaw were re-aimed in the same basis; the suite is
6 + 3 + 75 = **84 passed, 0 failed** (`cargo test --release`).

### The test played on the deployed page

`tools/probe-walk.mjs`, run at `https://alacripose.github.io/civilians`, log
`docs/evidence/phase8-walk-keys.json`:

| leg | from | to | displacement | dot with the camera's forward |
| --- | --- | --- | --- | --- |
| W only, intake hall to the corridor door | (0.00, 9.50) yaw 3.139 | (0.04, 4.49) | dz -5.01 m | **+1.000** |
| W only, through the corridor door | (0.04, 4.49) | (0.07, -3.81), the corridor | dz -8.30 m | **+1.000** |
| S only, corridor back to the intake hall | (0.07, -3.81) | (0.04, 7.85) | dz +11.66 m | **-1.000** |

The heading never changed. The door is opened once with E between the two W legs; no leg uses any
key but its own.

Full playthrough to the ending on the deployed page (`tools/play.mjs`, log
`docs/evidence/phase8-play-controls.log`): exit 0, `end: found 4, central true, save 584 bytes`,
`reload: found 4 -> 4, save 584 -> 560 bytes, central true`.

## 2. Atmosphere

- **Dust in the beam, and only in the beam** (`:1221`): every lamp fixture carries its own cone of
  points (`makeLampFixture`), born inside the shaft's radius at the bulb and widening to the floor,
  moving down on the frame clock and reborn at the top; they go out with the bulb.
  Read from the page: `__civAir()` = 700 room motes, **32 of 32 lamps carry beam dust**, 24 steam
  puffs.
- **Steam** (`:1229`): four plumes of camera-facing puffs (`makeSteam`) at the pit's pump, the
  foundry floor, a corridor joint and an intake-hall drain, rising, spreading and thinning.
- The family has no particle renderer of its own (only Deadlock `.vmat` particle material names in
  `alacripose-landing`), so the project's own point-cloud plus the family's material approach is
  what this follows: `src/visual.ts::makeLampFixture`, `makeSteam`, `makeDust`.

## 3. Light, per space

One hemisphere light for the whole facility is replaced by a low global fill plus a fill light per
space with its own colour and strength: intake hall, corridor, machine hall, pump house, the pit,
foundry, ruin (`src/main.ts::SPACES`). The lamps stay as they were, per kind, with the threat
dimming. `__civLightAt(x, y, z)` sums the lights that are in the scene with the falloff a Three.js
point light uses.

Read on the deployed page (`docs/evidence/phase8-air-light.json`), a chest-height point in each
room:

| room | light | after one lamp is switched off | change |
| --- | --- | --- | --- |
| intake hall | 12.1218 | 10.2054 | **-1.9164** |
| corridor | 15.1502 | 15.0846 | -0.0656 |
| machine hall | 9.0945 | 9.0939 | -0.0006 |
| pump house | 12.3365 | 12.3365 | 0 |
| the pit | 5.9933 | 5.9933 | 0 |
| foundry | 10.5815 | 10.5815 | 0 |
| ruin | 6.9935 | 6.7747 | -0.2188 |

The hall's own lamp (`lamp-0`, 1.9164 before, gone after) is the whole change there; the ruin falls
by what the same lamp spilled through the open hall, 7 m away; the pit and the foundry do not move.

## 4. The entity

- A limb through the opening: when the body folds, one arm goes out ahead of it
  (`EntityRig.reach`, shown by `poseEntity` under 1.3 m).
- A shadow before the body: one ray from the body's chest along its facing, and the shadow goes up on
  the wall it walks at, thinning with distance (`EntityRig.ahead`, placed in `updateEntity`).
- Animation: the walk phase is driven by the distance the core moved the body, the torso swings and
  the head turns off the facing.
- Nothing whole in a room: `docs/evidence/d-32-entity-in-the-hall.png` (cropped by the frame) and
  `d-33-entity-folded-in-the-hatch.png` (folded, seen down the stub).

## 5. Stills

Taken on the deployed page, `docs/evidence/d-*`:

| file | what it is | contract |
| --- | --- | --- |
| `d-02-corridor.png` | the corridor, both walls and its lamp in one frame — the pose that used to be a door close-up | `:324` `:332` |
| `d-02a-corridor-door.png` | the old pose, kept under its own name so earlier pairs still have their frame | — |
| `d-40-foundry.png` | the foundry, dust in both shafts | `:1221` `:1229` |
| `d-41-hall-material-pass.png` | the intake hall's materials and its light pool | `:307` `:322` |
| `d-09-lamp-lit.png`, `d-10-lamp-switched-off.png` | the same lamp before and after one E | `:333` `:334` |
| `d-42-pump-house-plant.png` | the pump from the pit's own floor, with its plume | `:1221` |
| `d-43b-foundry-press.png` | the press with the ram's gap and the flywheel in one frame; only the camera moved | `:1221`-`:1232` |
| `d-46-control-cabinet.png` | the control cabinet's panel and its indicator column | `:1221`-`:1232` |
| `d-32-entity-in-the-hall.png`, `d-44-entity-wide.png` | the entity, close and wide | `:355` `:1404` |
| `d-33-entity-folded-in-the-hatch.png` | the folded body in the low hatch, viewed rather than skipped | `:355` `:1420` |
| `d-47-entity-shadow-on-the-wall.png` | the entity and the wall it is walking at | `:355` |

## 6. Sound (`:1243`-`:1245`, Phase 7 `:1464`)

The family sound registers were read first (`F:/Documents/family_sound_registers/AGENTS.md`,
`docs/CATALOGUE-CONTRACT.md`): the catalogue is identity and curation only, and `audio_ref/` holds 64
copyrighted MP3s as reference bytes, not assets. So every CIVILIANS sound is authored in this tree by
`tools/make-sound.mjs` — deterministic 16-bit mono PCM, committed, no words and no music.

| file | bytes | seconds | contract |
| --- | --- | --- | --- |
| `public/sound/vent.wav` | 176444 | 4.00 | `:374` the building's air |
| `public/sound/machine_porter.wav` | 88244 | 2.00 | `:419` |
| `public/sound/machine_fitter.wav` | 88244 | 2.00 | `:419` |
| `public/sound/machine_sweeper.wav` | 88244 | 2.00 | `:419` |
| `public/sound/machine_idle.wav` | 88244 | 2.00 | `:419` the same machine stopped |
| `public/sound/entity_move.wav` | 70604 | 1.60 | `:402` |
| `public/sound/entity_presence.wav` | 132344 | 3.00 | `:402` a body standing still |
| `public/sound/step_concrete.wav` | 14156 | 0.32 | `:1245` by surface |
| `public/sound/step_metal.wav` | 14156 | 0.32 | `:1245` by surface |
| `public/sound/step_grate.wav` | 14156 | 0.32 | `:1245` by surface |
| `public/sound/step_walk.wav` | 9746 | 0.22 | fallback footstep |
| `public/sound/step_crouch.wav` | 8864 | 0.20 | fallback crouched step |
| `public/sound/door_shut.wav` | 33120 | 0.75 | a shut door is a noise |
| `public/sound/lamp_hum.wav` | 264644 | 6.00 | `:374` a lit lamp |
| `public/sound/ambient_foundry.wav` | 176444 | 4.00 | `:374` the district's bed |
| `public/sound/ambient_pit.wav` | 176444 | 4.00 | `:374` the district's bed |

Read on the deployed page (`docs/evidence/phase8-audio-deployed.json`): audio started, authored
`true`, **12 placed sources**, **all 16 files decoded** with the lengths above, and the levels each
source was given:

- ventilation bed 0.22;
- machine signatures `[0, 0.0139, 0.3729]` and the same machines' idle ticks `[0.2214, 0, 0]` — the
  one that stands is ticking, the two that walk are not;
- entity movement 0.4739, wall loss 0.222; presence 0 (it was moving);
- lamp hum 0.0644 at the nearest lit lamp; the foundry and pit beds 0, because the civilian stood in
  the intake hall.

Wiring: the footstep file is chosen by a downward ray from the eye onto the drawn floor slab
(`mesh.userData.floor`: metal, grate, concrete); the hum is placed at the nearest **lit** lamp; each
machine crossfades between its signature and its idle; the district bed follows the room.

## 7. Commits and checks

| commit | what |
| --- | --- |
| `b8f8562` | walk from the camera's own basis, in one place |
| `cd0cf8d` | each space its own air and light, and the thing a limb |
| `54c6b17` | sixteen authored files, by surface and by state |

`cargo test --release`: 6 + 3 + 75 = 84 passed. `tsc --noEmit` clean. `npm run build` clean.
CI `pages` on `54c6b17`: run 48621909032, conclusion **success**.

## 8. Still not done

- The wall shadow (`EntityRig.ahead`) is placed by a ray and is visible when the body walks at a wall
  within 3.4 m; the deployed still `d-47` shows the body and the wall, and I did not capture a frame
  where the shadow rectangle is clearly in shot.
- The corridor still changed pose, so the earlier `02-corridor.png` pair no longer compares frame for
  frame; the old pose is kept as `corridor-door`.
- The eight `.wav` files are binary, and the devkit text door refused them (`stdin-read-failed`), so
  they carry no `prove-write` receipt. They are generated by the receipted `tools/make-sound.mjs`.
- The district beds are placed and audible only in their own district; no still or run has been taken
  inside the foundry with the page's audio started, so that bed is wired and measured at 0, not heard.
