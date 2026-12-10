# Civilians materials: the pbr.vfx `.vmat` pipeline

Ticket `T-CIVILIANS-0071`. The material model is no longer a canvas map and a Phong colour in the
renderer. Every surface the player sees is a `.vmat` under `materials/`, the renderer reads it, and
the family's own reader and viewer are the code this follows.

## What is produced

| Piece | Path |
|---|---|
| Ten surfaces, one per material in the contract plus the floor and the entity | `materials/*.vmat` (see the table) |
| Their textures, five per surface | `materials/<surface>_{color,normal,rough,ao,mask}.png` |
| The family defaults, held in this tree | `materials/default/{default_mask,default_ao,default_rough}.png` |
| The texture writer (deterministic) | `tools/make-materials.mjs` |
| The reader and the shading | `src/vmat.ts` |
| The material table, generated from the files | `docs/evidence/phase8-materials-table.md` (`tools/materials-table.mjs`) |
| The family search, with quotes | `docs/evidence/phase8-family-pbr-vfx.md` |
| Receipts for every authored file | `docs/evidence/phase8-material-receipts.txt` (19 of 19 held) |
| The contract test | `core/tests/materials.rs` |

The `.vmat` is the source of truth. `src/visual.ts` now holds a name per core material number and no
colour; the test fails if `shininess`, `MAT_COLOR` or a `MeshPhongMaterial` comes back into
`src/visual.ts`, `src/main.ts` or `src/vmat.ts`.

## What the family does, and what we followed

`alacripose-landing/tools/build_npr_materials.py` is the family's `.vmat` reader, and
`alacripose-landing/index.html` is its NPR viewer. `src/vmat.ts` follows the reader's line parse and
field names and the viewer's tint mask, occlusion, stepped diffuse, fresnel rim and inverted-hull
outline. The quotes and the search that shows no other family folder does this are in
`phase8-family-pbr-vfx.md`.

Three adaptations, named in the code:

1. the family step is applied to the summed direct light of this level's lighting pass, not to one
   key direction, because a level has many lamps and fog, and lighting must stay manipulable
   (contract 5.2 line 334);
2. the family's absolute floor is lowered from 0.42 to 0.26 of the surface colour, so a dark room
   keeps its light falloff;
3. the outline shell is drawn in ink instead of additively: at level scale the additive shells of
   neighbouring boxes add up to a white wireframe (seen on the foundry stairs, fixed in `440cbc0`).

`TextureMetalness1` and `TextureRoughness1` are carried in every `.vmat` and shown in the table, but
neither the family shader nor ours consumes a metalness value: the family reads the normal map and
no PBR term. That is the family's behaviour, stated so it is not mistaken for an omission.

## Test

`core/tests/materials.rs` reads every `.vmat` as the family reader does and fails when:

- a surface named by the contract has no `.vmat`;
- a `.vmat` is not `pbr.vfx`, or has no `F_USE_NPR_LIGHTING`, `F_SOLID_COLOR_OUTLINE`,
  `F_SELF_ILLUM`, `F_DETAIL` flag;
- one of the eleven groups is missing from the file (and from `VariableState`);
- one of the eight texture fields is missing;
- a channel that must be an image is a flat constant;
- a texture it names is not in the tree;
- the renderer holds a colour or a roughness of its own.

Proven to fail on a broken file, then pass again:

```
materials/zz-broken.vmat names TextureColor1 = materials/missing_color.png, which is not in the tree
test result: FAILED. 2 passed; 1 failed
...
test result: ok. 3 passed; 0 failed
```

Suite from a real run (`cargo test --release`): **6 + 3 + 75 = 84 passed, 0 failed.** `npx tsc
--noEmit` clean. `npm run build` clean.

## Screenshots

All captured from `https://alacripose.github.io/civilians/` after the deploy of `440cbc0`. "Before" is
the same pose from the previous visual pass (`docs/evidence/phase7-after-*.png`), which used the canvas
maps and the Phong material.

| Shot | Before | After | What changed | Contract line |
|---|---|---|---|---|
| Intake hall | `phase7-after-41-hall-material-pass.png` | `phase8-after-41-hall-material-pass.png` | Board-marked concrete with tie holes at their real spacing, slab joints in the floor, a warm pool at the threshold; the walls are one material read from `industrial-concrete.vmat` | 5.1 line 316 (painterly, strong shapes, not noise); 5.1 lines 310-312 (concrete, steel) |
| Corridor | `phase7-after-02-corridor.png` | `phase8-after-02-corridor.png` | The same corridor in painted steel plates with seams and rivets, cable and conduit runs carried on their own materials | 5.1 lines 311-312 (painted steel, cables, pipes) |
| Corridor, lamp lit | `phase7-after-02b-corridor-lamp.png` | `phase8-after-02b-corridor-lamp.png` | The sodium lamp's halo and its pool on the plates; the rim on the ceiling edges is the `.vmat` mask, not a hard-coded highlight | 5.2 line 332 (sodium lamps); line 334 (lighting manipulable) |
| Lamp lit, close | `phase7-after-09-lamp-lit.png` | `phase8-after-09-lamp-lit.png` | Warm halo, lit ceiling | 5.2 lines 332, 334 |
| The same lamp switched off | `phase7-after-10-lamp-switched-off.png` | `phase8-after-10-lamp-switched-off.png` | Dark housing, cool room, the emergency light still red | 5.2 lines 332, 334; "darkness must not be a black screen" |
| Foundry | `phase7-after-40-foundry.png` | `phase8-after-40-foundry.png` | Riveted plates on the stairs with an ink outline, cast joints in the floor, poured light shafts | 5.1 lines 311-312 (riveted metal, mechanical assemblies); 5.3 scale |
| The entity | `phase7-after-32-entity-in-the-hall.png` | `phase8-after-32-entity-in-the-hall.png` | Hide shaded from `entity.vmat`: dark tint, wet mask, wide rim, so the body reads as a silhouette | 5.3 line 355 (rarely shown whole) |

The palette is still desaturated (5.2 line 324): every tint in the table is a low-saturation grey,
and the only saturated colour in the stills is the lamp and the emergency light.

## What is not done

- A playthrough on this build is running; its log is `docs/evidence/phase8-play-materials.log`.
- The old canvas surface maps are still in `src/visual.ts`'s `MAP_DRAW`; they are no longer used by
  any surface and their removal is a separate cleanup.
- Metalness and roughness are carried in the `.vmat` and unread, as the family's shader leaves them.
