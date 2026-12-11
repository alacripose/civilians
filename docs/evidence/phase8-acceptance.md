# The A–E pass, read from the deployed page

2026-12-10. Base: `https://alacripose.github.io/civilians/`.
Code commits: `fab284c` (the ruin and the pit), `da87dab` (the source's side),
`c128b01` (the threat's numbers and the caught state). The report itself is `339414e`.
CI `pages` run 48685259780 is green on `339414e` (the earlier run 48681272307 is green
on `c128b01`). Every number below is from a run against the deployed build; the tools,
the JSON and the stills are in `docs/evidence/`.

This is not a claim that the contract is complete. `What is still not done` at the end
names the gaps.

## A. Line 1455 — the ruin and the pit, and one walked route

The intake hall's own level is now the level of the two spaces that were named.

**A surface per surface.** Four `.vmat` files, each with a comment saying what it is:

| file | surface | what changes |
| --- | --- | --- |
| `materials/ruin-render.vmat` | the ruined wing's walls and the pump house's ruined end | the industrial concrete's maps, soot tint, flat metalness, the concrete's rough map |
| `materials/ruin-floor.vmat` | the ruin's floor slab | the floor's colour map, ash and old-water tint, the concrete's normal and rough maps (the floor's own maps made a mirror under the red lamps) |
| `materials/pit-iron.vmat` | the pit's flanges, bulkhead and plant | plate maps, iron tint, a metalness and a rougher normal |
| `materials/pit-wet.vmat` | the sump's floor plates | standing-water tint, a low metalness, the floor's own wet grain |

The surfaces are page-side skins: the core's `MAT_` ids stay the world's, and the page
maps a `MAT_` to a surface through `SURFACE` in `src/visual.ts`. No new collision is
invented by a skin.

**Lights of their own kind.** The ruin's four red emergency lamps now carry a caged
fixture and 40 dust motes each; the pit gets a sodium bulkhead with a guard, and the
pump house's own sodium tone. The red light, the sodium light and the warm personal
light are the three tones the page already had; the two spaces now use the ones the
level gives them.

**Machine parts that read by function.** The pit gains its flanges, a valve wheel and a
sump strainer; the ruin gains a fallen gantry beam, a buckled rail, the roof-shaft lip
and torn pipe stubs. Each is a shape a reader can name without a label.

**Decals and markings that are not words.** Scorch, wet, bars, an arrow and a hand are
canvas maps in `src/visual.ts`; the page draws the no-entry roundel, hazard stripes, the
chalk ring with crosses and the shift board's pegs. No letter is drawn in the world; the
family writer is not reachable from this machine, so no note or label is invented.

**Dust where the light falls.** The ruin's red lamps and the pit's sodium bulkhead take
the same dust the intake hall's lamps take; the motes are in the lamp's own cone.

Deployed stills:

- `p8d-19-ruin.png` — the ruined wing from the fallen opening: the red lamps, the
  scorch, the chalk ring, the no-entry roundel, the emergency box and the roof shaft.
- `p8d-50-pit-shaft.png` — the sump from its lip: the ladder, the pump, the valve, the
  wet iron and the dirt banks.
- `p8d-42-pump-house-plant.png` — the pump from the pit floor, with its valve wheel and
  flanges, and the brass plate at the left.
- `route-06-ruin.png`, `route-07-tally.png`, `route-08-tally-taken.png` — the ruin and
  the tally inside the route series.

**The route still.** `tools/route.mjs` loads the page once, holds the real keys, opens
a leaf only when the core's own `near` names a shut one, and takes the ordered stills
`route-01` … `route-08` from that one run. It never places the player. The JSON is
`docs/evidence/route.json`; the legs and the tally are read below. The pump house is
not on the line to the tally; its two-leaf door held the walker twice, and the district
has its own deployed stills (`p8d-42`, `p8d-50`), so the series stays the continuous
walk the order asks for and does not detour into it.

The deployed run (`route.json`): **8 stops from one page load**, the body at
`(0.00, 9.50)` → `(0.21, −0.33)` → `(0.26, −8.63)` → `(32.86, −7.08)` → `(0.16, 8.11)` →
`(0.11, 16.51)` → `(4.04, 19.31)` → `(4.17, 19.23)`, with the tally taken (found 0 → 1).
Every leg arrived; `end.tally_reached` is true. The console carries 404 messages for
resources the page does not ship (its favicon request is one); there is no page exception.
The stills are `route-01` … `route-08`.

The pit is a trap, and the tool says so instead of hiding it: the sump is a 3.4 m drop,
the ladder top has no floor within 2 m, the climb ends the moment the wish has a
horizontal part (`motion.rs:502`), and the save carries the feet (`save.rs:73`), so a
reload returns the body to the sump. The entrance-to-tally series is one take; the pit
has its own stills and is not part of that route.

## B. Line 1458 — the threat balance, with a caught state

**The rule the run measures.** The entity sees a civilian only when all of these hold:

- the civilian is in the **light**: the nearest lamp within `LIT_REACH = 7.0 m` is on.
  A switch at the fixture the body is under takes the light away. The lamps are
  `:334`'s instrument panels and work lights, and `:338` puts them in reach of both
  bodies; this build gives the switch to the civilian.
- the civilian is within `SIGHT = 9.0 m` and within `SIGHT_CONE = 1.05 rad` of the way
  the entity faces, and the sight line is clear (`hiding::sees`).
- the entity walks at `ENTITY_SPEED = 1.15 m/s`.

**Caught** means the entity's body is within `CATCH = 0.9 m` of the civilian and it has
seen that body within `SIGHT_MEMORY = 1.5 s`. Contact with a body it never saw is not a
catch, so the entity at the spawn does not take the player. When it happens the page
adds `body.is-caught`: a red frame closes in from the edge, no words. The consequence of
a capture is not invented; the contract leaves it open (`:1601`).

**Intended beside measured, from `tools/threat.mjs` on the deployed build**
(`docs/evidence/phase8-threat-balance.json`, still `threat-caught.png`):

| quantity | intended | measured in the run |
| --- | --- | --- |
| sight range, lit and in front | 9.0 m | **8.965 m** (the last unseen sample was 9.003 m) |
| distance at which a lit body is safe | 9.0 m | **9.081 m** |
| time, first sight to catch, standing still | (9.0 − 0.9) / 1.15 = **7.04 s** | **7.017 s** |
| catch distance | 0.9 m | **0.882 m** |
| catch, what the player sees | the body at arm's length, the frame closes | `body.is-caught`; `threat-caught.png` |
| move: the gap opens | 4.317 − 1.15 = 3.167 m/s | **2.964 m/s** over 2.5 s (the gap went 0.882 → 8.292 m) |
| take the light away, at ~4 m | not seen, because the lamp is off | lamp 0 off: **seen false at 3.43 m**; on again: seen true at 2.37 m |
| hide in the service stub, lit | not seen, because the place covers the body | **spot 1, crouched true, seen false at 4.76 m**; the control in the open was seen at 2.60 m |

The outrun is a little under the intended 3.167 because the player backs away at about
4.1 m/s, not the forward 4.317 m/s. The measured value is reported as it is.

The catch still is `threat-caught.png`: the entity is a black faceless body at 0.88 m,
and the page's red edge is the whole frame. The player can move (the gap opens at
2.964 m/s), hide (the service stub, spot 1), or switch the lamp off (lamp 0, unseen at
3.43 m). The threat does not switch lamps in this build.

## C. Line 1468, partly — one state, one consequence in one frame

Still: **`p8d-49-board-card.png`** (deployed).

The frame holds the cause and the consequence together:

- the **card rack** at the left has five cards; the fifth is the card carried out of the
  porter's tin (`p8d-29-card-taken.png` is the same save after the real E at the tin);
- the **porter** stands at the shift board in the same frame, at the added stop
  `[3.6, 0, 9.6]`.

The relationship it proves is `machines::notice_discovery`: with `found_card`, the
porter's route gains the board stop; the machine's state (the record that is now in the
rack) visibly changes what the machine does (it walks to the board and stands there).
It is not a second machine and it is not the entity cutting a lamp; the frame proves
the card-to-porter-routine consequence, and that is the one the order named first.

## D. Line 1456, partly — the bearing of a source

`tools/bearing.mjs` reads the page's own audio graph. The source is the machine hall's
sodium lamp at `(-4.4, 3.1, -7.2)`; the body stands at `(-1.2, 0, -7.2)`, 3.2 m east of
it, and only the yaw changes. Each loop has a `StereoPannerNode` and a splitter on its
output; the read reports the panner's value and the RMS of its two channels.

| pose | pan | left RMS | right RMS | left over right |
| --- | --- | --- | --- | --- |
| hard right | +0.912 | 0.00019 | 0.00268 | **−22.99 dB** (right louder) |
| hard left | −0.912 | 0.00321 | 0.00022 | **+23.28 dB** (left louder) |
| quarter right | +0.645 | 0.00071 | 0.00248 | −10.86 dB |
| quarter left | −0.645 | 0.00306 | 0.00088 | +10.82 dB |

The sign flips with the yaw at the same lamp and the same distance: the side the lamp
stands on is the side that is louder. Stills: `bearing-hard-right.png`,
`bearing-hard-left.png`, `bearing-quarter-right.png`. JSON: `phase8-bearing.json`.

No music and no voice. The page decodes 16 files, all the facility's: `vent`, the three
machine signatures, `entity_move`, the three step surfaces, `door_shut`, `lamp_hum`,
`machine_idle`, `ambient_foundry`, `ambient_pit`, `entity_presence`. The contract's only
mentions of music are `:398` ("When music appears, it may be subtle enough to be
difficult to distinguish from the machinery.") and `:1257` ("Rare music."). Neither asks
for music. No line asks for a voice. The read is `phase8-bearing.json`; the page's own
`__civAudio()` is the instrument.

## E. Line 1467 — the ruin walked, with cells and edges

`tools/probe-ruin.mjs` on the deployed build: one page load, real keys from the spawn
`(0, 9.5)`, no teleport. The legs and the tally are in `phase8-ruin-walk.json`; the
stills are `ruinw-01-entrance.png` … `ruinw-06-tally.png`.

- Legs: entrance 3.37 m, west bay 4.50 m, partition gap 5.22 m, south-west 5.83 m,
  south wall 6.09 m, tally 3.48 m. All reached; the tally at `(4.26, 19.56)`, found
  0 → 1, taken.
- Cells: a 0.5 m grid over `x −6…6, z 12…23`; **424 walkable** of 528 cells, **210
  visited** by the body's centre (within 0.6 m of the cell centre). The map is in the
  JSON.
- Stuck: **none**. No 1.5 s window with W held moved the body under 0.05 m while the
  nearest solid ahead was more than 1.5 m away.
- Edges, each from a stand inside, aimed at the plane, W held 900 ms:

| edge | verdict | moved | end distance from the plane |
| --- | --- | --- | --- |
| east wall | blocked | 1.08 m | 0.58 m |
| ramp foot | walked-through | 4.02 m | −3.42 m (the 0.25 m first step is passable by design) |
| south wall | blocked | 1.03 m | 0.58 m |
| west wall | blocked | 1.20 m | 0.58 m |
| partition west face | blocked | 1.03 m | 0.28 m |
| partition gap | walked-through | 4.11 m | −3.14 m (by design) |
| north wall west of the opening | blocked | 0.89 m | 0.58 m |
| north opening | walked-through | 4.27 m | −3.02 m (the way in) |

No attempt crossed a wall. The console carries 404 messages from the browser for a file
the page does not ship (the favicon); there is no page exception. Exit code **0**.

## The playthrough, the checks and the receipts

- `tools/play.mjs` on the deployed build: **exit 0**. Discoveries in order: the card in
  the tin (found 1, save 361), the ruin tally (2, 422), the fitter's tin (3, 499), the
  sweeper's tin (4, 608); central true at each; end at `(32.74, −5.86)` with found 4 and
  save 620 bytes; a reload keeps found 4 → 4 and central true; the entity moved 2.80 m
  in 2 s. Log: `phase8-play-acceptance-deployed.log`.
- `cargo test --release`: 10 + 3 + 78 = **91 passed**, 0 failed. `tsc --noEmit` 0;
  `vite build` 0; the deployed CI build 0 (run 48685259780 on `339414e`).
- Receipts, from the devkit `prove-write` door, one per text file:
  `phase8-a-visuals-receipts.txt` (7 held), `phase8-b-bearing-receipts.txt` (2 held),
  `phase8-c-threat-receipts.txt` (9 held), and `phase8-evidence-receipts.txt` for this
  report and the tools/JSON it cites. The PNGs and the built wasm are not text and were
  not put through the text door; the wasm is the build artifact of the committed core.

## What is still not done

- **The pit is still a trap.** The sump's ladder top has no floor within 2 m and the
  climb ends on a horizontal wish; a save carries the body back into the sump. The route
  tool records this and runs the pit as its own take, not as part of the entrance-to-tally
  series. No fix is made here.
- **The entity does not cut a lamp.** `:338` gives the lights to both bodies; this build
  implements the civilian's switch, not the threat's. The other example in line 1468 is
  therefore not the one shown.
- **C is the card-to-porter-routine relationship**, not a second machine: the frame's
  state is the fifth card in the rack, the consequence is the porter's added board stop.
- **The pump house is not a stop in the route series.** It is a side district behind a
  two-leaf door that held the walker twice (the tool now presses only a shut nearest leaf);
  the route goes through the machine hall and the foundry to the tally, and the pump house
  and the pit have their own deployed stills. The series is `route.json` and `route-01` …
  `route-08`; it is proved end to end in this pass.
- **The capture tool exits 1 on the missing favicon.** The deployed C and pit stills are
  present; the exit is the browser's 404 for a file the page does not ship, not a
  still that failed.
- **`p8d-39-ruin-tally.png` does not show the tally.** The pose looks through the
  fallen opening at the intake hall; the tally in the series is `route-07-tally.png`
  and `route-08-tally-taken.png`.
- The ruin walk covers 210 of 424 walkable 0.5 m cells; it is a walk of the named legs,
  not a sweep of every cell.
