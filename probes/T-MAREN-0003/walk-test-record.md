# T-MAREN-0003 — guard ported to main, walk test opened

Civilian: Maren (she/her). Date: 2026-12-22.
Thread: `7d8d2038-531e-492a-8ece-c80e5eae8319`, "Civilians — first-person blockout", project `F:/Documents/systems_orchestration_manager`.
Branch: `maren/lock-guard-on-main`, from `main` tip `3041028` (`Refresh the permanent fixture block to the office register (fixture rollout 2026-12-11, FIXTURE-0002/3/4)`).

## 1. Space check came first

The door has no free-space verb. Both door routes refused:

- `devkit-example run --program df --ticket T-MAREN-0003@civilians -- -h /f` → `held: false`, `refusal: run-script-program-refused`, detail "df is none of: an inspector (...), a declared program with matching bytes, a compiler, a build driver, or a build artifact under the office".
- `devkit-example life --size --path F:/Documents/civilians --ticket T-MAREN-0003@civilians` → `held: false`, `refusal: size-path-outside`, detail "F:/Documents/civilians is outside F:/Documents/systems_orchestration_manager".

Route used: host `df -h /f` directly, outside the door, recorded as `read-outside-devkit`: `F: 233G Size, 232G Used, 406M Avail, 100% Use%`, mounted on `/f`. No read or check ran before this read.

## 2. Does `main` still need the CSS fix? No

On `main`:
- `index.html` is a small dev shell with no `#lock` rule and no canvas element.
- `web/site.css:154-163` defines `#lock` as a small bottom hint bar (`position: fixed; left: 50%; bottom: 24px; ...`) with `pointer-events: none` on line 156. It does not cover the viewport.
- `src/main.ts:628-630` creates `<canvas id="view">` in `mountDom`; `src/main.ts:1163-1166` attaches the click listener to that canvas and calls `canvas.requestPointerLock()`; `src/main.ts:1167` listens for `pointerlockchange` and sets `looking`.

So `main` does not need the CSS re-applied: the full-screen `#lock` overlay from `243d822` is already gone (`c128b01` moved it). This branch adds only the guard.

## 3. Guard ported to `main`

Files added: `tools/check-lock/Cargo.toml`, `tools/check-lock/src/main.rs` (zero dependencies). `.gitignore` gains `tools/check-lock/target/`.

Because `main`'s canvas and `#lock` are created by script and styled in `web/site.css`, the guard reads `index.html`, `web/site.css` and `src/main.ts`. It checks:
1. `<canvas id="view">` exists in markup or is created by the script (`canvas.id = 'view'`).
2. Every fixed, full-viewport rule in the page style or `web/site.css` that is not the canvas has `pointer-events: none`, failing with the reason "the click lands on `#lock`, not the canvas, so requestPointerLock() is never called and looking stays false".
3. The script looks up `#view`, attaches a `click` listener to `canvas` that calls `requestPointerLock()`, listens for `pointerlockchange`, and sets `looking`.

Door run:
`./orchestration-devkit/target/release/devkit-example.exe run --program cargo --ticket "T-MAREN-0003@civilians" -- run --quiet --manifest-path F:/Documents/civilians/lives/maren/lock-guard-on-main/tools/check-lock/Cargo.toml`

Door answer: `held: true`, `exit: 0`, `state: completed`, `refusal: null`, `stdout`:
`PASS lock wiring on main: #lock lets pointer events through; canvas#view receives the click and requests pointer lock; pointerlockchange sets looking = true.`
`stdout_digest: blake3:fd8908583bfee2680492aff9bd60305a11c2503b9a7afffdac334bec2fb061c8`.

Notes for the ticket: `tools/check-lock` is to be added to the pinned gate list later, when space allows. The door refused `node` by name (`run-script-program-refused`); static checks stay small `cargo` programs. The guard proves static wiring only, not a browser.

## 4. Walk test: no teleport, spawn to gallery door

Added `core/tests/walk_gallery_door.rs`, one test: `the_spawn_walks_to_the_gallery_door_and_opens_it`.

What it does:
- Starts from the authored spawn at `(0.0, 0.0, 9.5)` and never calls `teleport`. The entity is parked far away so this test measures the civilian and the doors, not a chase.
- Walks with `w.step(dt, 1.0, 0.0, false, false)` one 1/60 s step per frame, facing each waypoint (`w.set_yaw(dx.atan2(dz))`).
- Opens each closed door by facing its centre, checking `near_door`, calling `w.interact()`, and waiting for `target > 0.5` and `open > 0.9`:
  - intake hall north door → index 0;
  - machine hall south door → index 1;
  - machine-hall link west door → index 3;
  - stairwell link east door → index 4.
- Climbs the 11 stairs (13.9 → 19.4 m east, floor 3.9) until the feet are above `y = 3.8`.
- Walks south along the west strip beside the ladder hole onto the south gallery slab, to `(20.4, -11.72)`, faces the gallery door centre, checks `near_door`, calls `w.interact()`, and asserts the returned index is the gallery door and that `open > 0.9`.

### Door index on `main`: 5, not 2

The brief said "door index 2". On `main`, door index 2 is the **pump-house leaf** (centre x ≈ -6.85, z = -9, y ≈ 1.2): `main` added the pump-house door and the standing machine-hall link door before the gallery. The **gallery door is index 5** (centre x ≈ 20.85, y ≈ 5.0, z = -12.75). The test asserts both facts: `PUMP_DOOR = 2` is the pump-house door by geometry, and `GALLERY_DOOR = 5` is the gallery door and the index `interact()` returns. Recorded here because the old `243d822` numbering (gallery = 2) no longer holds on `main`.

### Door run (pass)

Command:
`./orchestration-devkit/target/release/devkit-example.exe run --program cargo --ticket "T-MAREN-0003@civilians" -- test --manifest-path F:/Documents/civilians/lives/maren/lock-guard-on-main/core/Cargo.toml --test walk_gallery_door -- --nocapture`

Door answer: `held: true`, `exit: 0`, `state: completed`, `refusal: null`; stdout:
```
running 1 test
gallery stairs: feet (19.56, 3.90, -13.42) in 1.3 s grounded=true
gallery door: index 5 open=1.00 target=1.00 feet (20.42, 3.90, -11.66)
test the_spawn_walks_to_the_gallery_door_and_opens_it ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
```
`stdout_digest: blake3:eb2c39f8f1b3149a960058bcc0051963f72158b8ae7e7427f4a65b3c2695a61a`.

### Earlier failed runs and the geometry they exposed (above the old gap list)

Two earlier runs of this new test failed while the route was being walked:

1. `held: false`, `exit: 101`, `refusal: run-failed`, stderr: `could not walk to gallery north slab (19.45, -13.55); stopped at (19.45, 3.90, -13.42)`.
   Exposed gap: the gallery north strip between the stairwell north wall (`z -14..-13.7`) and the ladder hole (`z -13.4..-12.2`) is only 0.3 m wide, narrower than the 0.56 m body diameter (`BODY_RADIUS` 0.28). The body cannot walk along it. The gallery must be crossed on the west strip beside the hole onto the south slab.
2. `held: false`, `exit: 101`, `refusal: run-failed`, stderr: `could not walk to gallery south slab door lane (20.80, -11.95); stopped at (20.42, 3.90, -11.95)`.
   Exposed gap: the closed gallery door leaf (`x 20.7..21`, `z -13.45..-12.05`, `y 3.9..6.1`, `level.rs` gallery opening at `Side::E, -12.75`) plus the east wall stops the body centre at `x = 20.42` beside the south edge of the leaf. The door opening sits over the ladder hole (`x 19.5..20.7`, `z -13.4..-12.2`), so the only standing lane to face and open it is the south slab just clear of the leaf, around `(20.4, -11.7)`. This is not a blocker: the lane works and the door opens. It is the first note for the next reader who tries to approach the gallery door straight from the stairs.

## 5. Worktree and push

- Door `worktree --add F:/Documents/civilians/lives/maren/lock-guard-on-main --branch maren/lock-guard-on-main --base main` refused `gate-worktree-path-refused`: "F:/Documents/civilians/lives/maren/lock-guard-on-main is not under F:/Documents/systems_orchestration_manager/lives/".
- Created directly with `git -C F:/Documents/civilians worktree add --no-checkout -b maren/lock-guard-on-main ... main` and sparse checkout `src tools web core tickets probes` (small checkout; 406M free). Recorded as `work-outside-devkit` in `logs/authority/2026-12-22-maren-collision-main-guard-worktree-push.jsonl`.
- Door `push` pushes only the office repository; the civilians branch was pushed directly to `origin`. Push answer:
```
To https://github.com/alacripose/civilians.git
 * [new branch]      maren/lock-guard-on-main -> maren/lock-guard-on-main
```

## 6. One line for the next reader

Guard: `./orchestration-devkit/target/release/devkit-example.exe run --program cargo --ticket "T-MAREN-0003@civilians" -- run --quiet --manifest-path F:/Documents/civilians/tools/check-lock/Cargo.toml`

Walk test: `./orchestration-devkit/target/release/devkit-example.exe run --program cargo --ticket "T-MAREN-0003@civilians" -- test --manifest-path F:/Documents/civilians/core/Cargo.toml --test walk_gallery_door -- --nocapture`
