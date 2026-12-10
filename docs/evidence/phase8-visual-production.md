# Production pass: light, machines, marks, and the strafe

Ticket `T-CIVILIANS-0071`. This follows the `.vmat` material work (`phase8-materials.md`), which
stands. Nothing here re-does it.

## 1. The A and D fix: it landed, and here is the proof

- **Commit** `bc03084` "Put D on the camera's right and A on its left".
- **Source** `core/src/motion.rs:568` `wish_direction`, returning
  `(forward * sin_yaw - strafe * cos_yaw, forward * cos_yaw + strafe * sin_yaw)` (lines 590-593).
- **Test** `core/tests/probe.rs:3044` `d_moves_to_the_camera_right_and_a_to_its_left`. It is written in
  the camera's own terms: `camera_forward = (sin yaw, cos yaw)` and
  `camera_right = (-cos yaw, sin yaw)`, then requires `D·right > +0.99` and `A·right < -0.99` at
  yaw 0 and yaw 1.2, and checks that forward keeps its sign on the axis and on the diagonal.
- **Proven to fail on the old code.** The old pairing was put back in `motion.rs` and the test run:

  ```
  test d_moves_to_the_camera_right_and_a_to_its_left ... FAILED
  at yaw 0, D moved (1.000, 0.000); its dot with the camera's right is -1.000, not +1
  ```

  The expression was restored and the test passed again: `1 passed; 0 failed`.

The fix is at the source, not in the key codes: `KeyD` still means `strafe = +1`.

## 2. The stills, on the deployed page

Captured with `CIV_URL=https://alacripose.github.io/civilians CIV_PREFIX=prod-`. The page is the
deploy of `3a6c7c2` (the pump still was re-taken after `19ae2df`).

| File | What it shows now | Contract |
|---|---|---|
| `prod-41-hall-material-pass.png` | The intake hall: board-marked concrete walls with tie holes at their real spacing, a ribbed panel band, a slab floor with its joints, and a **drain grate** at the floor's left. A door at the left carries the hazard chevron at its foot and the district's circle mark; beyond it a lit passage pools warm light on the floor. A **stencil triangle** with a bar under it is painted on the right wall. The wall foot carries a **dark grime band**. Warm lamp pools and a red glow sit on the ceiling. | 5.1 line 316 (painterly, strong shapes), 310-312 (materials), 5.2 line 324 (desaturated) |
| `prod-02b-corridor-lamp.png` | The service corridor down its length: stencilled triangles on both walls, a **sodium lamp** with a caged bulkhead and a cone of lit air that **fades at the floor**, a hazard band at the far door's foot, painted lanes on the floor, and a red warning beacon at the right. The dark end still reads as structure, not as a hole. | 5.2 line 332 (sodium lamps), 334 (lighting manipulable), 330 (darkness readable) |
| `prod-40-foundry.png` | The foundry: concrete with formwork bands, a riveted plate mass at the right with a large drum, soft **light shafts that fade** from the ceiling, floor plates with drains, and a warm pool at the left opening. | 5.1 lines 311-312 (riveted metal, assemblies), 5.3 scale |
| `prod-09-lamp-lit.png` | The intake lamp lit, from below: a bright panel inside a halo, the guard's bars crossing it in silhouette, warm light on the ceiling tiles. | 5.2 lines 332, 334 |
| `prod-10-lamp-switched-off.png` | The same lamp switched off: a **dark panel**, the ceiling tiles still readable, and the emergency red still bleeding at the lower right. | 5.2 lines 332, 334; 330 |
| `prod-32-entity-in-the-hall.png` | The thing that comes looking: a tall thin body with a long head, two ribs, arms past its knees, standing in the hall beside a porter, dark against a lit floor, with a **soft contact shadow**. | 5.3 line 355 |
| `prod-36-entity-in-the-vent.png` | The same body **folded and compressed in the crawl duct**, sideways, only part of it in the lit length of the duct. This is the still that answers "rarely shown whole". | 5.3 line 355 |
| `prod-42-pump-house-plant.png` | The pump house at the bottom of its pit: a **pump** broadside — a riveted barrel, a painted volute, a suction riser — on a cast plinth, with a drain grate in the floor and a steel ceiling with pipe runs above. | 5.1 line 1221-1232 (machines) |
| `prod-43-foundry-machines.png` | The foundry's **press**: two uprights, a crown, a ram and bolster between them, a **flywheel** on the side, and a control box at a hand's height. | 1221-1232 |
| `prod-45-foundry-hoist.png` | The foundry's **hoist**: a mast on a cast base, a jib arm, a chain of eight links and a hook hanging where a body would not stand. | 1221-1232 |

I viewed all of these except `prod-33-entity-folded-in-the-hatch.png`.

## 3. What the pass changed

**Light is a kind, not a colour** (`:332`). `makeLampFixture(tone, centre, kind)` now builds the
fixture the kind needs: a caged bulkhead with two rings for sodium, a long trough with a diffuser
face for a cool work light, a small domed guard for a warning. `main.ts` reads the kind from the lamp's
material (`MAT_LAMP_SODIUM`, `MAT_LAMP_COOL`, `MAT_LAMP_RED`, else warm).

**The shaft is air.** It was a cone with an even alpha, and at level scale it read as a tinted pane
across the foundry. It is now a `ShaderMaterial` whose alpha fades at the bulb and at the floor, at
0.026 strength (0.014 for red) and a narrower radius. This is an extension of the family's
`NPR_FRAG` idea — a screen-space-free, per-fragment fade — and it is named here because the family
viewer has no shaft term at all.

**A threat changes the light** (`:334`). `applyLamps` lowers a lit lamp's power when the entity is
within 9 m, with a stutter on a 7.3 rad/s wave. It is measurable: `window.__civLampPower()` returns
each lamp's intensity this frame.

**The facility's machines** (`:1221`-`:1232`). `plantProps` adds a pump, a press, a hoist and a
control cabinet, each built to its function. They sit on the floor the core actually has: the pump at
`y = -3.45` on the pit's slab, because a probe of the brush list (`tools/probe-brushes.mjs`) showed the
pit floor there, and the pump house's structural column at `(-20.6, -9.2)` is why the pump is at
`(-22.4, -11.4)` and not where it was first put.

**Marks, dirt and drains** (`:1221`-`:1232`). `markings` reads the brush list and puts a grime band at
the foot of every wall of 4 m or more on both faces, one **stencil** per face (a triangle over a bar —
the same mark language the doors carry), a **drain** in each floor slab on a 6 m grid, and a
hand-drawn **ring of strokes** on the ruin floor. No mark is a word: the contract leaves prose to the
family writer (`:1584`).

**The entity** (`:355`). Its chest carries two ribs instead of three, in its own surface; the spine
carries the walk and the head turns off the body's facing; the contact shadow is a soft radial plane
instead of a hard black disc. It is shown compressed in the duct and folded in the hatch, not standing
whole in a room.

## 4. Evidence

- **Checks:** `cargo test --release` = **6 + 3 + 75 = 84 passed, 0 failed**; `npx tsc --noEmit` clean;
  `npm run build` clean.
- **Commits:** `3a6c7c2` (light kinds, threat lighting, plant machines, markings, brush probe),
  `19ae2df` (the pump broadside). CI `pages`: run `48614332038` success on `3a6c7c2`, run
  `48615027988` success on `19ae2df`.
- **Playthrough** on the deploy of `3a6c7c2`, `docs/evidence/phase8-play-production.log`, exit 0:

  ```
  spawn: (0.00, 9.50) yaw 0.000 locked true found 0 central false
    KeyE at the card in the tin (crouched): found 1, central true, save 337
    KeyE at the ruin tally: found 2, central true, save 386
    KeyE at the fitter's tin: found 3, central true, save 487
    KeyE at the sweeper's tin: found 4, central true, save 560
  end: found 4, central true, save 608 bytes, at (33.37, -5.76)
  reload: found 4 -> 4, save 608 -> 572 bytes, central true
  entity live: (-1.28, 9.09) -> (-3.44, 9.92), 2.32 m in 2 s
  ```

- **Receipts:** `docs/evidence/phase8-production-receipts.txt`, 5 of 5 held for `src/visual.ts`,
  `src/main.ts`, `tools/capture.mjs`, `tools/probe-space.mjs`, `tools/probe-brushes.mjs`.
- **Probes:** `tools/probe-brushes.mjs` prints the core's brush list for a region (it is how the pit
  floor and the column were found); `tools/probe-space.mjs` samples `civ_solid_at` on a grid.

## 5. What is still not done

- The pump reads as a pump but it is small in its pit and the camera must stand in the pit to see it.
- The press's flywheel is on the side away from the frame in `prod-43`; one still does not show the
  ram and the flywheel together.
- The corridor's close pose (`?shot=corridor`) faces a door 1.5 m away, so it is a close-up, not a
  corridor; `corridor-lamp` is the corridor still. The pose was fixed for before/after pairs and was
  not changed for that reason.
- Dust is 700 points in a box that follows the viewer; it does not gather in the lamp shafts, and
  there is no steam or smoke.
- Lighting still has one hemisphere fill and one ambient term for the whole facility. A district's
  own light is the difference, but the fill is not per-district.
- The entity has no attack, no reach and no sound of its own beyond its footfalls; line 355's
  "rarely shown whole" is met by framing and by compression, not by an animation of a limb coming
  through a wall.
- Not every machine role has a still: the porter, fitter and sweeper are in the earlier passes'
  stills, and the control cabinet has no still of its own.

This is a production pass, not a finished look. The page no longer reads as the blockout: surfaces are
`.vmat`-driven, light is four kinds with their own fixtures, the facility has machines that do not
walk, and its surfaces carry the dirt and marks a working building has.
