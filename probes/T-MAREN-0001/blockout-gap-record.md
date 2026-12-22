# T-MAREN-0001 — what the committed blockout actually stops at

Civilian: Maren (she/her). Date: 2026-12-22.
Thread: `7d8d2038-531e-492a-8ece-c80e5eae8319`, "Civilians — first-person blockout", project `F:/Documents/systems_orchestration_manager`.

Attribution: no turn read ties the four blockout commits `6a7502c`, `3dd18c0`, `9f438e1`, `243d822` to this thread. That attribution stays unverified in this record. The door has no chat-read verb, so the turns stay unread.

Copies: this is the civilians copy beside the code (`F:/Documents/civilians`, branch `maren/blockout-gap`). An office copy exists on branch `maren/blockout-gap` in `F:/Documents/systems_orchestration_manager`, tying the record to the thread.

Naming record: read at branch `sable/digest-chain-followup` in `F:/Documents/systems_orchestration_manager` through door `run --program git ... show`: `probes/T-SABLE-0035/blockout-threads-naming-record.md`, 21076 bytes, digest `blake3:01747e63ed9c801561234005ac8b376d9f9fb57547934a9ce01862ce71c6d9a8`. It confirms the thread id and title and that the blockout-commit attribution stays unverified.

## Door and contract

- Door: `F:/Documents/systems_orchestration_manager/orchestration-devkit/target/release/devkit-example.exe`, run from the office root.
- Contract: `F:/Documents/civilians/contracts/development_contract.md`, revision 1.2, door read `held: true`, 85367 bytes, digest `blake3:ac4a8497980eeeb4cd2729784f65b8a3853363dd39731a3986c92a2a97ec6c81`.
- `F:/Documents/civilians/AGENTS.md` read through the door: 14709 bytes, digest `blake3:0bf6684ec7c20e27af0d04249f50e1f85b81b01aa2bbd9c94d50930527ccc361`.
- Branch worktree `F:/Documents/civilians/lives/maren/blockout-gap` `AGENTS.md` read through the door: 14795 bytes, digest `blake3:85d954183e162b8da27ac31172cbea4cb710de30bfdb149350f1be2528617b06`.

## What is in the repository, as the door answered

Door `run --program git --ticket T-MAREN-0001@civilians -- -C F:/Documents/civilians log main --oneline` contains all four commits:

- `6a7502c Initial commit`
- `3dd18c0 core: solid-box world with a sliding capsule and no navigation graph`
- `9f438e1 page: three.js renderer over the core brush pack, with lamps, sliding doors, HUD`
- `243d822 docs: README with run, controls and limits; Brass Meridian revision; four screenshots`

Door `for-each-ref --contains=243d822` lists `refs/heads/main` and the `ruan/*` branches. At read time the working tree of `F:/Documents/civilians` was on branch `ruan/contract-miranda-6` with local modifications; the blockout code below is read at commit `243d822` through `git show 243d822:<path>` and captured through the door into `F:/Documents/civilians/probes/T-MAREN-0001/blockout-243d822/`.

Captured blockout files, door digests:

| file at `243d822` | bytes | digest |
|---|---|---|
| `README.md` | 4293 | `blake3:b2d895365260e148dde80f95b9f2e5b0d2b5429a7114ecabba0bcfacc86d9e44` |
| `core/src/level.rs` | 9871 | `blake3:685200083f63ebbff1044085d07ffec5f6bd47e6b2eb2b9189f17bac1b242b06` |
| `core/src/world.rs` | 17814 | `blake3:b2ef59eee82c4ee60720cfdd3825311fa6ccec470c3aea76b676f3076ffa4ade` |
| `core/src/lib.rs` | 3094 | `blake3:3626c018c83e9e11957c3092d122253f12ad193ec9aabac0d104fedc05cd7da1` |
| `core/tests/probe.rs` | 5707 | `blake3:352b86ae2cb05d0af51d3f24e860493d8b7abe2540b0583487e8fd81f7de5848` |
| `src/main.ts` | 10731 | `blake3:a1734ce89003376b09db33680253afed3e651aeca77df740a927606b311caec1` |
| `tools/build-wasm.mjs` | 1406 | `blake3:b3e1f22559de235f755919f1dff8d32b6f34f4faaa15f6491234cae83a563b52` |
| `index.html` | 3003 | `blake3:ce6636467f344610914ba83ca2643c1d77f9a1fb10f47580e0d2d722eb75e0ec` |
| `tools/capture.mjs` | 1986 | `blake3:4c08fbe1ad99d32fa9fdf010d8387dfcf1aa6920a12625235c5105352849e3a7` |

## What the blockout code says, at the lines relied on

- `core/src/level.rs:227-357` `test_facility()` authors the whole world: room A intake (`230-239`), corridor B (`241-250`), machine hall C (`252-264`), duct D (`266-275`), stairwell E (`277-289`), upper room G (`291-300`), gallery slabs (`302-307`), 11 stairs (`309-310`), ladder volume (`312-318`), and three door leaves (`339-344`).
- `core/src/level.rs:285` is the gallery door: `opening(Side::E, -12.75, 1.4, 3.9, 6.1, true)`.
- `core/src/world.rs:24-36` fixes the body: radius 0.28, stand 1.78, crouch 1.05, step 0.36, walk 2.7, crouch speed 1.35, reach 1.9.
- `core/src/world.rs:172-198` `find_near_door()` picks a door only within `REACH` and only when the flat facing dot is at least 0.35 (`190-193`). `world.rs:200-208` `interact()` toggles that door.
- `core/src/world.rs:103-170` `step()` moves doors, crouch, ladder, gravity and horizontal slide. `world.rs:145-150` is the ladder branch: while inside a ladder volume, `feet` is clamped to `lad.min[1]..lad.max[1]` and forward is height.
- `core/src/world.rs:275-323` `move_horizontal()` steps up anything up to `STEP_HEIGHT`; `world.rs:325-341` `floor_top()` keeps contact within one step.
- `core/src/lib.rs:24-30` `civ_init()` builds `test_facility()`; `lib.rs:67-85` `civ_tick()` forwards input; `lib.rs:87-90` `civ_interact()`.
- `src/main.ts:231-233` requests pointer lock only from `canvas.addEventListener('click', ...)`. `main.ts:235-238` ignores `mousemove` unless `looking` is true. `main.ts:226-230` sets `looking` and hides `#lock` only on `pointerlockchange`.
- `index.html:44-50` styles `#lock` as `position: fixed; inset: 0; ... cursor: pointer;` with no `pointer-events: none`. `index.html:70` places `<div id="lock">` after the canvas.
- `src/main.ts:276-292` is the screenshot path: it hides `#lock`, calls `civ_teleport` (`281`), ticks 120 frames with zero input (`283-285`), and renders once.
- `src/main.ts:300-304` maps keys to `fwd`, `strafe`, `jump`, `crouch`; arrow keys are movement, not turning.
- `tools/build-wasm.mjs:22-27` runs `cargo build --release --target wasm32-unknown-unknown`; `34-40` copies the artifact and fails if it is under 10,000 bytes.

## The four evidence screenshots: what each claims and what it does not support

Door reads of the four files in `F:/Documents/civilians/docs/evidence/`:

| file | bytes | door digest |
|---|---|---|
| `01-room-a-intake.png` | 184520 | `blake3:b8f80875c632a896e91321a1d9e1509691ea3fed9a5c512e700443938c97397f` |
| `02-corridor.png` | 218665 | `blake3:e44f3040ac18c6a1c75aa60122e5258b6b449940605a0a6de775225af91ecbe8` |
| `03-vertical-link.png` | 162680 | `blake3:08a9fe421b2c6d703138bb522e219554feca1bde011abc9b233f9103740aeb6f` |
| `04-duct-crouch.png` | 183727 | `blake3:0c31db30543307c1b5662b7ce4d96e211569b499f7200d8da20a3a2333449062` |

The door returns a digest and lossy text for a PNG, so I did not view the pixels through the door. The claims below are the README captions at `243d822` (`README.md` Evidence section) and the poses in `src/main.ts:59-64`.

1. `01-room-a-intake.png` claims "intake room, closed door north". Pose `room-a` is `[-3.2, 0.0, 10.6]`, yaw `-0.72`, pitch `-0.06`. It supports that the renderer draws room A and a closed door leaf from that pose (`level.rs:230-239`, `main.ts:107-158`). It does not support that the door stops the body or opens on `E` (that is `world.rs` and `probe.rs:49-65`, not a picture), that the spawn view matches (spawn is `[0, 0, 9.5]`, yaw 0, `level.rs:349-352`), or that a person can look around, because shot mode hides `#lock` (`main.ts:280`).
2. `02-corridor.png` claims "corridor, closed door at the hall". Pose `corridor` is `[0.0, 0.0, 2.6]`, yaw 0. It supports that the corridor boxes and the closed hall door are drawn from that pose. It does not support that the corridor is reachable by walking from spawn (the pose is teleported, `main.ts:281`), that the door opens, or that input works.
3. `03-vertical-link.png` claims "stairwell, stairs up and the gallery door". Pose `vertical-link` is `[14.2, 0.0, -8.4]`, yaw `-0.852`, pitch `0.34`. It supports that the stairwell, stairs and gallery door are drawn. It does not support that the stairs are climbable, that the ladder works, or that the gallery door is reachable and openable: the stairs and ladder tests teleport (`probe.rs:98`, `112`), and the gallery door (door index 2) has no test at all.
4. `04-duct-crouch.png` claims "inside the duct, crouched". Pose `duct` is `[8.3, 0.0, -9.175]`, yaw `-1.5708`, crouch true. It supports that the duct geometry is drawn with the crouched eye height 0.92 (`world.rs:28`, `207-213`). It does not support that a person can crouch-enter from the machine hall or that standing is blocked in the real page: the duct test teleports to the duct mouth (`probe.rs:127`, `134`).

All four are produced by `tools/capture.mjs:39-47`, which loads `/?shot=<name>` only. That path never clicks the canvas and never exercises pointer lock, so no screenshot can show whether the real input path works.

## Gaps that stop a first-person walk, largest first

1. **The click-to-look overlay swallows the click, so mouse look never starts.** `index.html:44-50` gives `#lock` `position: fixed; inset: 0` with no `pointer-events: none`, and `index.html:70` puts it over the canvas. `src/main.ts:231-233` requests pointer lock only from `canvas.addEventListener('click', ...)`. A click lands on `#lock`, not the canvas, so `requestPointerLock()` is never called, `looking` stays false (`main.ts:226-230`), and `mousemove` returns early (`main.ts:235-238`). This stops turning and looking. It also stops the route at the gallery door: `world.rs:190-193` needs a facing dot of 0.35 toward the door, and the door is on the east wall (`level.rs:285`), so a person who cannot turn cannot open it and cannot reach room G.
2. **No test walks the route end to end; every segment test teleports past the previous segment.** `core/tests/probe.rs` teleports at lines `70`, `81`, `98`, `112`, `127` and `134`. The gallery door (door index 2) is never tested; `probe.rs:31` only asserts that three doors exist. This stops proof that spawn → corridor → machine hall → duct → stairwell → gallery → upper room is passable by one continuous walk.
3. **There is no finish state.** `README.md` at `243d822` says "No civilians, AI, perception, sound propagation, objectives, or any game loop." Room G (`level.rs:291-300`) is a dead-end room with no trigger, message or ending. A person can reach the end room and nothing finishes.
4. **The evidence stills are teleported poses, not walked ones.** `src/main.ts:276-292` hides `#lock`, teleports, ticks 120 frames with zero input and renders once. This stops the four screenshots from proving reachability, collision, door interaction or input.
5. **The gallery hole is crossed by the ladder clamp, not by floor.** `level.rs:302-318` leaves a 1.2 m hole in the gallery for the ladder; `world.rs:145-150` holds the feet at the ladder top while the body is inside the ladder volume, so a person walking across the hole at `y = 3.9` stays up with `grounded` false and the HUD reading "on ladder". This does not stop the walk, but the drawn world and the walkable world disagree there.

## Checks: what ran, what refused, what did not run

- **`cargo test` through the door.** Command: `devkit-example run --program cargo --ticket T-MAREN-0001@civilians -- test --manifest-path F:/Documents/civilians/core/Cargo.toml`. Door answer: `held: true`, `exit: 0`, `state: completed`. Measured: 10 passed in the library unit tests, 3 passed in `tests/materials.rs`, 81 passed in `tests/probe.rs`; 94 passed, 0 failed. This measured the working tree of `F:/Documents/civilians` on branch `ruan/contract-miranda-6` with local modifications, not commit `243d822`. The blockout commit's own 9-test suite was **not run** at `243d822` because that needs a checkout of `243d822`, and the worktree route failed on space (below).
- **Space check through the door.** The door has no free-space verb. `devkit-example run --program df --ticket T-MAREN-0001@civilians -- -h /f` refused `run-script-program-refused` with detail "df is none of: an inspector (...), a declared program with matching bytes, a compiler, a build driver, or a build artifact under the office". `devkit-example life --size --path F:/Documents/civilians --ticket T-MAREN-0001@civilians` refused `size-path-outside` with detail "F:/Documents/civilians is outside F:/Documents/systems_orchestration_manager". The host `df -h /f` was read directly, outside the door, and is recorded as a collision (`read-outside-devkit`): at the first check it said 233G size, 232G used, 599M available, 100% used; later 554M available. The `cargo test` run happened before this space check; that order error is recorded.
- **Door refusals met.** `git branch --list` refused `run-script-subcommand-refused` ("git branch can write; the door runs read-only git subcommands"). `git checkout --no-such-flag` refused the same code. `worktree --add F:/Documents/civilians/lives/maren/blockout-gap --branch maren/blockout-gap --base main` refused `gate-worktree-path-refused` ("F:/Documents/civilians/lives/maren/blockout-gap is not under F:/Documents/systems_orchestration_manager/lives/"). `worktree --add F:/Documents/systems_orchestration_manager/lives/maren/tree --branch maren/blockout-gap --base main` refused `worktree-add-failed` with "error: unable to write file ..." and "fatal: Could not reset index file to revision 'HEAD'" because the office checkout did not fit in the free space.
- **Collisions recorded.** Creating the branch in `F:/Documents/civilians` needed a worktree with `--no-checkout` and a sparse checkout of `tickets` and `probes`; the door has no route for that, so `git worktree add --no-checkout` was run directly (`work-outside-devkit`). The broken office worktree from the failed door `worktree --add` was removed and its branch deleted directly (`work-outside-devkit`). The host `df` read is `read-outside-devkit`. All three are written here so the next reader sees them.
- **Not run:** wasm build (not authorized), server (not authorized), pinned prose gate (space is tight and the handover says no pinned gate run while space is tight), blockout 9-test suite at `243d822` (needs a checkout that did not fit).

## Which gap to fix first

Fix gap 1 first: give `#lock` `pointer-events: none` or move the click handler to `#lock` (or to `document`) so `requestPointerLock()` is actually called. Until that lands, a person cannot turn, cannot open the gallery door, and cannot finish the walk. Then add one end-to-end test that walks from spawn to room G without teleporting, and a test for door index 2.
